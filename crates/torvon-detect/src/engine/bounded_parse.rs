//! One parse that gives up when the clock of the file runs out.

use std::ops::ControlFlow;

use tree_sitter::{Language, ParseOptions, ParseState, Parser, Point, Tree};

use super::limits::FileClock;

/// The tree of `source`, or `None` when the parse did not finish in time.
#[must_use]
pub fn parse_within(grammar: &Language, source: &[u8], clock: &FileClock) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(grammar).ok()?;
    let mut progress = |_: &ParseState| {
        if clock.expired() {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let mut read = |offset: usize, _: Point| -> &[u8] { source.get(offset..).unwrap_or(&[]) };
    let options = ParseOptions::new().progress_callback(&mut progress);
    parser.parse_with_options(&mut read, None, Some(options))
}
