//! Turns any panic into a safe, documented failure: exit code 2.
//!
//! The panic payload is never printed, because it could contain scanned content.

use crate::exit_status::ExitStatus;
use std::io::Write;
use std::panic::PanicHookInfo;

/// Installs the hook. Call it first, before any work.
pub fn install() {
    std::panic::set_hook(Box::new(|info| {
        let _ = writeln!(std::io::stderr(), "{}", message(info));
        std::process::exit(ExitStatus::CouldNotComplete.code());
    }));
}

fn message(info: &PanicHookInfo<'_>) -> String {
    let place = info.location().map_or_else(
        || "an unknown location".to_string(),
        |location| format!("{}:{}", location.file(), location.line()),
    );
    format!(
        "internal error: unexpected failure at {place}\n\
         Please report this problem and include the command you ran, not the scanned content."
    )
}
