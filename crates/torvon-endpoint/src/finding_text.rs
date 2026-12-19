//! The recommendation written with a finding: the class's fix, and its note when it has one.

use crate::taxonomy_load::TaxonomyClass;

/// The fix sentence, followed by the note.
pub fn recommendation(class: &TaxonomyClass) -> String {
    if class.note.is_empty() {
        class.fix.clone()
    } else {
        format!("{} {}", class.fix, class.note)
    }
}
