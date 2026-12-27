//! Proof for JavaScript, TypeScript and C#: the size and the algorithm are arguments of one
//! call.

use tree_sitter::Node;

use super::{partners, Proof, Scope, Site};
use crate::engine::text_guard;
use crate::engine::value_resolver::{resolve_number, resolve_text};

/// The size each call states for the key it makes, where it states one.
pub(super) fn stated_sizes<'a, 'tree: 'a>(
    scope: &Scope<'_, 'tree>,
    sizes: impl Iterator<Item = &'a Site<'tree>>,
) -> Vec<(&'a Site<'tree>, u32)> {
    sizes
        .filter_map(|site| Some((site, key_bits(scope, site)?)))
        .collect()
}

/// The keys proven by one call: a stated size whose call also names the algorithm.
pub(super) fn proofs(scope: &Scope<'_, '_>, stated: &[(&Site<'_>, u32)]) -> Vec<Proof> {
    stated
        .iter()
        .filter_map(|&(site, bits)| {
            let call = site.node.byte_range();
            let named = partners(scope, |other| other.byte_range() == call)?;
            Some(Proof {
                size_finding: site.finding,
                bits,
                named,
            })
        })
        .collect()
}

/// The size of the key the call makes. A script call states it as `modulusLength`: another
/// option the rule reads, `divisorLength`, is not the size of the key. A C# call states it as
/// the argument the rule captured.
fn key_bits(scope: &Scope<'_, '_>, site: &Site<'_>) -> Option<u32> {
    match site.node.kind() {
        "call_expression" => modulus_length(scope, site.node),
        "invocation_expression" | "object_creation_expression" => {
            scope.findings[site.finding].key_size
        }
        _ => None,
    }
}

fn modulus_length(scope: &Scope<'_, '_>, call: Node<'_>) -> Option<u32> {
    let options = call.child_by_field_name("arguments")?.named_child(1)?;
    let mut cursor = options.walk();
    let value = options
        .named_children(&mut cursor)
        .filter(|pair| pair.kind() == "pair")
        .find(|pair| {
            pair.child_by_field_name("key")
                .and_then(|key| resolve_text(key, scope.source, scope.constants))
                .is_some_and(|name| name == "modulusLength")
        })?
        .child_by_field_name("value")?;
    resolve_number(value, scope.source, scope.constants)
        .as_deref()
        .and_then(text_guard::key_size)
}
