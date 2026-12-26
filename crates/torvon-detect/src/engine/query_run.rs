//! Runs the combined query of one language over one parsed file: the rule hits, and what the
//! helper patterns note (comments, constants and imports).

use std::ops::{ControlFlow, Range};

use torvon_cbom::IncompleteReason;
use tree_sitter::{
    Node, QueryCursor, QueryCursorOptions, QueryCursorState, QueryMatch, StreamingIterator, Tree,
};

use super::import_gate::{ImportSet, MAX_BINDING_BYTES, MAX_IMPORT_SOURCE_BYTES};
use super::language_engine::LanguageEngine;
use super::limits::{FileClock, Limits, IN_PROGRESS_MATCHES};
use super::match_capture::{capture_node, capture_text, node_text};
use super::unvalued_names::for_each_unvalued_name;
use super::value_resolver::Constants;

/// A match of a query rule, with the nodes of the captures the engine reads.
pub(super) struct Hit<'tree> {
    pub(super) pattern: usize,
    pub(super) start: usize,
    /// The `@finding` node. A start byte alone is shared by chained calls.
    pub(super) node: Option<Node<'tree>>,
    pub(super) key_size: Option<Node<'tree>>,
    /// True when the rule needs the size: no size, no finding.
    pub(super) key_size_required: bool,
    pub(super) algorithm: Option<Node<'tree>>,
    /// The `@import_receiver` capture: the root name of the call's receiver.
    pub(super) import_receiver: Option<Node<'tree>>,
}

/// What the combined query found: comment ranges, rule hits, the constants and imports of the
/// file, and why it stopped early.
#[derive(Default)]
pub(super) struct QueryRun<'tree> {
    pub(super) comments: Vec<Range<usize>>,
    pub(super) hits: Vec<Hit<'tree>>,
    pub(super) constants: Constants<'tree>,
    pub(super) imports: ImportSet,
    pub(super) stopped: Option<IncompleteReason>,
}

impl LanguageEngine {
    pub(super) fn run_query<'tree>(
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
        for_each_unvalued_name(tree.root_node(), source, |name| {
            run.constants.bind_without_value(name);
        });
        if run.stopped.is_none() && expired {
            run.stopped = Some(IncompleteReason::TimeLimit);
        } else if run.stopped.is_none() && cursor.did_exceed_match_limit() {
            run.stopped = Some(IncompleteReason::MatchLimit);
        }
        run
    }

    /// Records what a helper pattern found: a comment, a declaration, an assignment or an
    /// import.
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
        let module = capture_node(found, self.captures.import_source)
            .and_then(|node| node_text(node, source, MAX_IMPORT_SOURCE_BYTES));
        if let Some(module) = module {
            let binding = capture_node(found, self.captures.import_binding)
                .and_then(|node| node_text(node, source, MAX_BINDING_BYTES));
            run.imports.add(module, binding);
        }
    }

    fn hit_of<'tree>(&self, found: &QueryMatch<'_, 'tree>) -> Hit<'tree> {
        let node = capture_node(found, self.captures.finding);
        Hit {
            pattern: found.pattern_index,
            start: node.map_or(0, |node| node.start_byte()),
            node,
            key_size: capture_node(found, self.captures.key_size)
                .or_else(|| capture_node(found, self.captures.key_size_maybe)),
            key_size_required: capture_node(found, self.captures.key_size).is_some(),
            algorithm: capture_node(found, self.captures.algorithm),
            import_receiver: capture_node(found, self.captures.import_receiver),
        }
    }
}
