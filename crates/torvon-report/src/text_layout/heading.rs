//! The title line of a section.

pub(crate) fn heading(name: &str) -> Vec<String> {
    vec![String::new(), format!("── {name} ──")]
}
