//! Proof for Java: a local variable is declared with `getInstance(<name>)` and the size is
//! given to that variable in the same block, once and for all. A parameter, a field, a variable
//! assigned again or one that receives another size proves nothing.

mod locals;

use super::{partners, Proof, Scope, Site};
use crate::engine::match_capture::node_text;
use locals::Locals;

/// The keys proven by the size calls of `sites`. The file is read once, however many there are.
pub(super) fn proofs<'a, 'tree: 'a>(
    scope: &Scope<'_, 'tree>,
    sites: impl Iterator<Item = &'a Site<'tree>>,
) -> Vec<Proof> {
    let sites: Vec<_> = sites.collect();
    if sites.is_empty() {
        return Vec::new();
    }
    let locals = Locals::read(scope);
    sites
        .into_iter()
        .filter_map(|site| proof(scope, &locals, site))
        .collect()
}

fn proof(scope: &Scope<'_, '_>, locals: &Locals<'_>, site: &Site<'_>) -> Option<Proof> {
    let bits = scope.findings[site.finding].key_size?;
    let value = locals.generator_of(site.node, bits)?;
    let method = node_text(
        value.child_by_field_name("name")?,
        scope.source,
        MAX_NAME_BYTES,
    )?;
    if value.kind() != "method_invocation" || method != "getInstance" {
        return None;
    }
    let named = partners(scope, |node| node.byte_range() == value.byte_range())?;
    Some(Proof {
        size_finding: site.finding,
        bits,
        named,
    })
}

/// Longest variable or method name read.
const MAX_NAME_BYTES: usize = 256;
