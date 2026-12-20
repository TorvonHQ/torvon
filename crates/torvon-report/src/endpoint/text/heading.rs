//! The title line of a section.

pub(super) fn heading(name: &str) -> Vec<String> {
    vec![String::new(), format!("── {name} ──")]
}
