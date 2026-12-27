//! The result line: targets, findings by severity and the exit code.

use crate::endpoint::model::{EndpointView, RunFacts};
use crate::endpoint::overview;
use crate::result_line;
use crate::text_layout::heading;

pub(super) fn lines(ordered: &[&EndpointView], run: &RunFacts) -> Vec<String> {
    let reached = ordered.iter().filter(|v| overview::is_measured(v)).count();
    let mut lines = heading("Result");
    let counts = result_line::counts(|severity| {
        ordered
            .iter()
            .flat_map(|view| &view.findings)
            .filter(|finding| finding.severity == severity)
            .count()
    });
    lines.push(format!(
        "  {reached} reached · {} failed · {counts}   {}",
        ordered.len() - reached,
        result_line::exit_note(run.exit_code, run.fail_on, run.strict_failed)
    ));
    lines
}
