//! Runs the compiled rules of one language over one file.

use std::collections::BTreeSet;

use torvon_cbom::{Family, IncompleteReason};
use torvon_rules::{AntiPattern, SearchScope};
use tree_sitter::{Node, Tree};

use super::bounded_parse::parse_within;
use super::comment_mask::mask;
use super::finding_record::{keep, Captured};
use super::found::FileAnalysis;
use super::hybrid_kem::HybridKems;
use super::import_gate::{ImportSet, MAX_BINDING_BYTES};
use super::key_binding::{self, Code, Site};
use super::language_engine::{CompiledRule, LanguageEngine, Matcher};
use super::limits::{FileClock, Limits};
use super::line_index::LineIndex;
use super::match_capture::node_text;
use super::query_run::{Hit, QueryRun};
use super::rsa_signature::{is_claimed, signature_of};
use super::site_dedup::{
    drop_generic_at_specific_sites, drop_valueless_at_valued_sites, keep_fullest_per_rule_site,
    RuleSiteCandidate,
};
use super::terraform::{refusal, File};
use super::value_resolver::{resolve_number, resolve_text, Constants};

const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

/// How often a regex scan looks at the clock, in matches.
const CLOCK_EVERY: usize = 64;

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
    imports: &'a ImportSet,
    root: Node<'a>,
}

/// The result of a file whose parse did not finish.
fn unfinished(clock: &FileClock) -> FileAnalysis {
    let reason = if clock.expired() {
        IncompleteReason::TimeLimit
    } else {
        IncompleteReason::ParseUnfinished
    };
    FileAnalysis {
        stopped: Some(reason),
        ..FileAnalysis::default()
    }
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
            return FileAnalysis {
                no_candidates: true,
                ..FileAnalysis::default()
            };
        }
        let clock = FileClock::start(limits);
        let mut found = FileAnalysis::default();
        // A refused file is parsed as empty, so the rules that read its bytes still run.
        let refused = self.guarded.then(|| refusal(source)).flatten();
        let parsed = refused.map_or(source, |_| &[][..]);
        let Some(tree) = parse_within(&self.grammar, parsed, &clock) else {
            return unfinished(&clock);
        };
        found.parsed = true;
        found.parse_errors = tree.root_node().has_error();
        let run = self.run_query(&tree, parsed, limits, &clock);
        found.stopped = run.stopped;
        let masked = mask(source, &run.comments);
        let lines = LineIndex::new(source);
        let scene = Scene {
            path,
            source,
            masked: &masked,
            lines: &lines,
            imports: &run.imports,
            root: tree.root_node(),
        };
        let mut seen = run.hits.len();
        self.keep_query_hits(&run, &scene, &mut found);
        let budget = Budget {
            limits,
            clock: &clock,
        };
        if found.stopped.is_none() {
            self.keep_regex_hits(&scene, &budget, &mut seen, &mut found);
        }
        self.keep_declared_hits(&tree, &scene, &budget, &mut found);
        found.stopped = found.stopped.or(refused);
        found.settle();
        found
    }

    /// The declaration rules, when the language has them and the file is not already stopped.
    fn keep_declared_hits(
        &self,
        tree: &Tree,
        scene: &Scene<'_>,
        budget: &Budget<'_>,
        found: &mut FileAnalysis,
    ) {
        if let Some(table) = self.declared.as_ref().filter(|_| found.stopped.is_none()) {
            let file = File {
                path: scene.path,
                tree,
                source: scene.source,
                limits: budget.limits,
                clock: budget.clock,
            };
            table.evaluate(&self.rules, &file, found);
        }
    }

    fn keep_query_hits(&self, run: &QueryRun<'_>, scene: &Scene<'_>, found: &mut FileAnalysis) {
        let mut allowed: Vec<Option<bool>> = vec![None; self.rules.len()];
        let mut accepted = Vec::new();
        // Rule and node of every hit that captured a value, resolved or not.
        let mut valued = BTreeSet::new();
        let claimed = self.claimed_hashes(run, scene);
        for hit in &run.hits {
            let Some(&index) = self.query_rules.get(hit.pattern - self.helper_patterns) else {
                continue;
            };
            let compiled = &self.rules[index];
            if !applies(compiled, scene, &mut allowed[index])
                || on_foreign_receiver(compiled, hit, scene)
                || is_claimed(&compiled.rule.id, value_at(hit), &claimed)
            {
                continue;
            }
            if hit.algorithm.is_some() {
                valued.insert((index, hit.start));
            }
            let Some(captured) = resolve_captures(compiled, hit, scene.source, &run.constants)
            else {
                continue;
            };
            accepted.push(RuleSiteCandidate {
                rule: index,
                site: (hit.start, hit.algorithm.map(|node| node.start_byte())),
                fullness: captured.fullness(),
                generic: yields_to_specific_rule(compiled),
                payload: (compiled, hit, captured),
            });
        }
        let fullest = keep_fullest_per_rule_site(drop_valueless_at_valued_sites(accepted, &valued));
        let kept = drop_generic_at_specific_sites(fullest);
        self.record_hits(kept, run, scene, found);
    }

    /// Byte offsets of the hash names that are part of an RSA signature.
    fn claimed_hashes(&self, run: &QueryRun<'_>, scene: &Scene<'_>) -> BTreeSet<usize> {
        run.hits
            .iter()
            .filter_map(|hit| {
                let index = self.query_rules.get(hit.pattern - self.helper_patterns)?;
                let rule = &self.rules[*index].rule.id;
                Some(signature_of(rule, hit.node?, scene.source)?.hash_at)
            })
            .collect()
    }

    /// Records the hits that are left, then what one of them says about another.
    fn record_hits(
        &self,
        kept: Vec<(&CompiledRule, &Hit<'_>, Captured)>,
        run: &QueryRun<'_>,
        scene: &Scene<'_>,
        found: &mut FileAnalysis,
    ) {
        let mut hybrids = HybridKems::default();
        let mut sites = Vec::new();
        for (compiled, hit, captured) in kept {
            let Some(finding) = keep(compiled, scene.lines.line_of(hit.start), &captured, found)
            else {
                continue;
            };
            if let Some(value) = hit.algorithm {
                hybrids.classify(finding, value, scene.source, &run.constants);
            }
            if let Some(node) = hit.node {
                if let Some(signature) = signature_of(&compiled.rule.id, node, scene.source) {
                    finding.algorithm = signature.name;
                    finding.family = Some(Family::Rsa);
                }
                sites.push(Site {
                    finding: found.findings.len() - 1,
                    node,
                    names_algorithm: hit.algorithm.is_some(),
                });
            }
        }
        let code = Code {
            root: scene.root,
            source: scene.source,
            constants: &run.constants,
        };
        key_binding::bind(self.language, &mut found.findings, &sites, &code);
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

fn value_at(hit: &Hit<'_>) -> Option<usize> {
    hit.algorithm.map(|node| node.start_byte())
}

/// True when the hit's `@import_receiver` is a name that only imports of other modules bind.
fn on_foreign_receiver(compiled: &CompiledRule, hit: &Hit<'_>, scene: &Scene<'_>) -> bool {
    hit.import_receiver
        .and_then(|node| node_text(node, scene.source, MAX_BINDING_BYTES))
        .is_some_and(|name| {
            scene
                .imports
                .binds_only_elsewhere(&compiled.rule.imports, name)
        })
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

/// True when the rule's file scope, context words and imports allow it to run on this file.
/// The answer for the words and imports is kept in `cache`, since many hits share one rule.
fn applies(compiled: &CompiledRule, scene: &Scene<'_>, cache: &mut Option<bool>) -> bool {
    if !compiled.rule.files.matches(scene.path) {
        return false;
    }
    let text = match compiled.rule.search {
        SearchScope::Code => scene.masked,
        SearchScope::Everywhere => scene.source,
    };
    *cache.get_or_insert_with(|| {
        compiled.context.holds(text) && scene.imports.admits(&compiled.rule.imports)
    })
}

/// True for a rule that implements a generic anti-pattern and so gives way to a specific rule
/// on the same call.
fn yields_to_specific_rule(compiled: &CompiledRule) -> bool {
    compiled
        .rule
        .anti_pattern
        .is_some_and(AntiPattern::yields_to_specific_rule)
}
