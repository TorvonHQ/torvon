//! Section 5: every listed library declared in a dependency manifest.

use torvon_cbom::Context;

use super::escape::shown;
use super::thousands::thousands;
use crate::model::{LibraryView, Report};

const NOTE: &str = "<p class=\"dim\">Each row is a library declared in a manifest or listed in a \
                    lock file. This does not show whether the code calls it. Each one is counted \
                    above as informational.</p>\n";

fn row(library: &LibraryView) -> String {
    let line = library
        .line
        .map_or_else(String::new, |line| format!(":{line}"));
    let version = match (&library.version, &library.version_spec) {
        (Some(resolved), _) => shown(resolved),
        (None, Some(written)) => {
            format!("{} <span class=\"dim\">as written</span>", shown(written))
        }
        (None, None) => "&ndash;".to_string(),
    };
    let context = match library.context {
        Context::Main => "main",
        Context::Test => "test",
    };
    format!(
        "<tr><td class=\"mono\">{package}</td><td>{package_type}</td><td class=\"mono\">{version}</td>\
         <td>{relation}</td><td class=\"mono\">{file}{line}</td><td><span class=\"tag\">{context}</span></td>\
         <td class=\"rec\">{recommendation}</td></tr>\n",
        package = shown(&library.package),
        package_type = library.package_type.as_str(),
        relation = library.relation.as_str(),
        file = shown(&library.file),
        recommendation = shown(&library.recommendation),
    )
}

/// Section 5.
pub(super) fn libraries(report: &Report) -> String {
    format!(
        "<section id=\"section-5\" aria-label=\"Declared libraries\">\n<h2>Declared libraries \
         <span class=\"dim\">&middot; {listed} listed</span></h2>\n{NOTE}\
         <div class=\"panel findings-scroll\" tabindex=\"0\" role=\"region\" aria-label=\"Libraries list\">\n<table>\n\
         <thead><tr><th>Library</th><th>Package type</th><th>Version</th><th>Relation</th><th>Location</th>\
         <th>Context</th><th>Recommendation</th></tr></thead>\n<tbody>\n{rows}</tbody>\n</table>\n</div>\n</section>\n",
        listed = thousands(report.libraries.len() as u64),
        rows = report.libraries.iter().map(row).collect::<String>(),
    )
}
