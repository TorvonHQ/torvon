//! Runs the compiled rules of one language over one file.

use std::ops::{ControlFlow, Range};

use torvon_cbom::IncompleteReason;
use torvon_rules::{AntiPattern, SearchScope, Severity};
use tree_sitter::{
    Node, QueryCursor, QueryCursorOptions, QueryCursorState, QueryMatch, StreamingIterator, Tree,
};

use super::bounded_parse::parse_within;
use super::comment_mask::mask;
use super::found::{FileAnalysis, RawFinding};
use super::language_engine::{CompiledRule, LanguageEngine, Matcher};
use super::limits::{FileClock, Limits, IN_PROGRESS_MATCHES};
use super::line_index::LineIndex;
use super::site_dedup::drop_generic_at_specific_sites;
use super::text_guard;
use super::value_resolver::{resolve_number, resolve_text, Constants};

const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

/// How often a regex scan looks at the clock, in matches.
const CLOCK_EVERY: usize = 64;

/// A match of a query rule, with the nodes of the captures the engine reads.
struct Hit<'tree> {
    pattern: usize,
    start: usize,
    key_size: Option<Node<'tree>>,
    /// True when the rule needs the size: no size, no finding.
    key_size_required: bool,
    algorithm: Option<Node<'tree>>,
}

/// What the combined query found: comment ranges, rule hits, the constants of the file, and
/// why it stopped early.
#[derive(Default)]
struct QueryRun<'tree> {
    comments: Vec<Range<usize>>,
    hits: Vec<Hit<'tree>>,
    constants: Constants<'tree>,
    stopped: Option<IncompleteReason>,
}

/// The limits of a file and the clock that is running for it.
struct Budget<'a> {
    limits: &'a Limits,
    clock: &'a FileClock,
}

/// The file as the rules see it.
struct Scene<'a> {
    path: &'a str,
    source: &'a [u8],
    masked: &'a [u8],
    lines: &'a LineIndex,
}

/// The values a hit captured, resolved and filtered.
#[derive(Default)]
struct Captured {
    algorithm: Option<String>,
    key_size: Option<String>,
}

impl LanguageEngine {
    /// Analyzes `source`, the bytes of the file at `path`. Never panics on hostile input; a
    /// file that cannot be finished within `limits` reports why and keeps what it found.
    #[must_use]
    pub fn analyze(&self, path: &str, source: &[u8], limits: &Limits) -> FileAnalysis {
        let source = source.strip_prefix(BYTE_ORDER_MARK).unwrap_or(source);
        if self
            .prefilter
            .as_ref()
            .is_some_and(|filter| !filter.is_match(source))
        {
            return FileAnalysis::default();
        }
        let clock = FileClock::start(limits);
        let mut found = FileAnalysis::default();
        let Some(tree) = parse_within(&self.grammar, source, &clock) else {
            found.stopped = Some(if clock.expired() {
                IncompleteReason::TimeLimit
            } else {
                IncompleteReason::ParseUnfinished
            });
            return found;
        };
        found.parsed = true;
        found.parse_errors = tree.root_node().has_error();
        let run = self.run_query(&tree, source, limits, &clock);
        found.stopped = run.stopped;
        let masked = mask(source, &run.comments);
        let lines = LineIndex::new(source);
        let scene = Scene {
            path,
            source,
            masked: &masked,
            lines: &lines,
        };
        let mut seen = run.hits.len();
        self.keep_query_hits(&run, &scene, &mut found);
        if found.stopped.is_none() {
            let budget = Budget {
                limits,
                clock: &clock,
            };
            self.keep_regex_hits(&scene, &budget, &mut seen, &mut found);
        }
        found.settle();
        found
    }

    fn run_query<'tree>(
        &self,
        tree: &'tree Tree,
        source: &[u8],
        limits: &Limits,
        clock: &FileClock,
    ) -> QueryRun<'tree> {
        let mut run = QueryRun::default();
        let mut cursor = QueryCursor::new();
        cursor.set_match_limit(IN_PROGRESS_MATCHES);
        let mut expired = false;
        let mut progress = |_: &QueryCursorState| {
            if clock.expired() {
                expired = true;
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        {
            let options = QueryCursorOptions::new().progress_callback(&mut progress);
            let mut matches =
                cursor.matches_with_options(&self.query, tree.root_node(), source, options);
            while let Some(found) = matches.next() {
                if found.pattern_index < self.helper_patterns {
                    self.note_helper(found, source, &mut run);
                } else if run.hits.len() >= limits.matches {
                    run.stopped = Some(IncompleteReason::MatchLimit);
                    break;
                } else {
                    run.hits.push(self.hit_of(found));
                }
            }
        }
        if run.stopped.is_none() && expired {
            run.stopped = Some(IncompleteReason::TimeLimit);
        } else if run.stopped.is_none() && cursor.did_exceed_match_limit() {
            run.stopped = Some(IncompleteReason::MatchLimit);
        }
        run
    }

    /// Records what a helper pattern found: a comment, a declaration or an assignment.
    fn note_helper<'tree>(
        &self,
        found: &QueryMatch<'_, 'tree>,
        source: &[u8],
        run: &mut QueryRun<'tree>,
    ) {
        if let Some(comment) = capture_node(found, self.captures.comment) {
            run.comments.push(comment.byte_range());
        }
        if let (Some(name), Some(value)) = (
            capture_text(found, self.captures.const_name, source),
            capture_node(found, self.captures.const_value),
        ) {
            run.constants.declare(name, value);
        }
        if let Some(name) = capture_text(found, self.captures.declared, source) {
            run.constants.count_declaration(name);
        }
        if let Some(name) = capture_text(found, self.captures.assigned, source) {
            run.constants.assign(name);
        }
    }

    fn hit_of<'tree>(&self, found: &QueryMatch<'_, 'tree>) -> Hit<'tree> {
        Hit {
            pattern: found.pattern_index,
            start: capture_node(found, self.captures.finding).map_or(0, |node| node.start_byte()),
            key_size: capture_node(found, self.captures.key_size)
                .or_else(|| capture_node(found, self.captures.key_size_maybe)),
            key_size_required: capture_node(found, self.captures.key_size).is_some(),
            algorithm: capture_node(found, self.captures.algorithm),
        }
    }

    fn keep_query_hits(&self, run: &QueryRun<'_>, scene: &Scene<'_>, found: &mut FileAnalysis) {
        let mut allowed: Vec<Option<bool>> = vec![None; self.rules.len()];
        let mut accepted = Vec::new();
        for hit in &run.hits {
            let Some(&index) = self.query_rules.get(hit.pattern - self.helper_patterns) else {
                continue;
            };
            let compiled = &self.rules[index];
            if !applies(compiled, scene, &mut allowed[index]) {
                continue;
            }
            let Some(captured) = resolve_captures(compiled, hit, scene.source, &run.constants)
            else {
                continue;
            };
            accepted.push((
                yields_to_specific_rule(compiled),
                hit.start,
                (compiled, hit, captured),
            ));
        }
        for (compiled, hit, captured) in drop_generic_at_specific_sites(accepted) {
            keep(compiled, scene.lines.line_of(hit.start), &captured, found);
        }
    }

    fn keep_regex_hits(
        &self,
        scene: &Scene<'_>,
        budget: &Budget<'_>,
        seen: &mut usize,
        found: &mut FileAnalysis,
    ) {
        for compiled in &self.rules {
            let Matcher::Regex(regex) = &compiled.matcher else {
                continue;
            };
            if budget.clock.expired() {
                found.stopped = Some(IncompleteReason::TimeLimit);
                return;
            }
            if !applies(compiled, scene, &mut None) {
                continue;
            }
            let text = match compiled.rule.search {
                SearchScope::Code => scene.masked,
                SearchScope::Everywhere => scene.source,
            };
            for (count, hit) in regex.find_iter(text).enumerate() {
                *seen += 1;
                if *seen > budget.limits.matches {
                    found.stopped = Some(IncompleteReason::MatchLimit);
                    return;
                }
                if count % CLOCK_EVERY == 0 && budget.clock.expired() {
                    found.stopped = Some(IncompleteReason::TimeLimit);
                    return;
                }
                keep(
                    compiled,
                    scene.lines.line_of(hit.start()),
                    &Captured::default(),
                    found,
                );
            }
        }
    }
}

/// The node a capture slot holds in a match, when the match has that capture.
fn capture_node<'tree>(found: &QueryMatch<'_, 'tree>, slot: Option<u32>) -> Option<Node<'tree>> {
    let index = slot?;
    found
        .captures()
        .iter()
        .find(|capture| capture.index == index)
        .map(|capture| capture.node)
}

/// The source text of a capture, when the match has it.
fn capture_text(found: &QueryMatch<'_, '_>, slot: Option<u32>, source: &[u8]) -> Option<String> {
    let node = capture_node(found, slot)?;
    source
        .get(node.byte_range())
        .map(|text| String::from_utf8_lossy(text).into_owned())
}

/// Resolves the captured nodes of `hit`. `None` drops the hit: an algorithm that cannot be
/// resolved, or one the rule's filter does not accept. A key size the rule needs (`@key_size`)
/// that cannot be resolved drops the hit too; one it can do without (`@key_size_maybe`) is
/// kept as an unknown size, because the finding is still true without it.
fn resolve_captures(
    compiled: &CompiledRule,
    hit: &Hit<'_>,
    source: &[u8],
    constants: &Constants<'_>,
) -> Option<Captured> {
    let algorithm = match hit.algorithm {
        None => None,
        Some(node) => {
            let name = resolve_text(node, source, constants)?;
            if compiled
                .algorithm_filter
                .as_ref()
                .is_some_and(|filter| !filter.is_match(name.as_bytes()))
            {
                return None;
            }
            Some(name)
        }
    };
    let key_size = hit
        .key_size
        .and_then(|node| resolve_number(node, source, constants));
    if hit.key_size_required && key_size.is_none() {
        return None;
    }
    Some(Captured {
        algorithm,
        key_size,
    })
}

/// True when the rule's file scope and context words allow it to run on this file. The answer
/// for the context words is kept in `cache`, since many hits share one rule.
fn applies(compiled: &CompiledRule, scene: &Scene<'_>, cache: &mut Option<bool>) -> bool {
    if !compiled.rule.files.matches(scene.path) {
        return false;
    }
    let text = match compiled.rule.search {
        SearchScope::Code => scene.masked,
        SearchScope::Everywhere => scene.source,
    };
    *cache.get_or_insert_with(|| compiled.context.holds(text))
}

/// Records a finding, or counts it as rejected when no algorithm name can be kept.
fn keep(compiled: &CompiledRule, line: u32, captured: &Captured, found: &mut FileAnalysis) {
    let rule = &compiled.rule;
    let (algorithm, key_size) = if rule.redact {
        (rule.algorithm.clone(), None)
    } else {
        let name = captured
            .algorithm
            .as_deref()
            .and_then(text_guard::algorithm)
            .or_else(|| rule.algorithm.clone());
        (
            name,
            captured.key_size.as_deref().and_then(text_guard::key_size),
        )
    };
    match algorithm {
        Some(algorithm) => found.findings.push(RawFinding {
            rule: rule.clone(),
            line,
            key_size,
            family: compiled.family_resolver.resolve(&algorithm),
            algorithm,
        }),
        None => found.rejected += 1,
    }
}

/// True for a rule that implements a generic anti-pattern and so gives way to a specific rule
/// on the same call.
fn yields_to_specific_rule(compiled: &CompiledRule) -> bool {
    compiled
        .rule
        .anti_pattern
        .is_some_and(AntiPattern::yields_to_specific_rule)
}

/// The severity a finding has: the rule's, or the key-size band's for a small key.
#[must_use]
pub fn severity_of(finding: &RawFinding) -> Severity {
    match (&finding.rule.severity_by_key_size, finding.key_size) {
        (Some(band), Some(bits)) if bits < band.below => band.severity,
        _ => finding.rule.severity,
    }
}
