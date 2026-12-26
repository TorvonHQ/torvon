//! Which findings of one file are about the same key: the one that states a size and the one
//! that names the algorithm. When the code proves it, both get the same name, primitive and
//! size, so they land on one asset, and both keep the family of the key. A size a script or C#
//! call states is also kept on its finding when no algorithm is proven.

mod java_generator;
mod same_call;

use torvon_cbom::{AssetKind, Family, Pqc, Primitive};
use torvon_rules::AntiPattern;
use tree_sitter::Node;

use super::found::RawFinding;
use super::value_resolver::Constants;
use crate::language::SourceLanguage;

/// Where a finding of a query rule was made.
pub(super) struct Site<'tree> {
    /// Index of the finding.
    pub finding: usize,
    /// Its `@finding` node.
    pub node: Node<'tree>,
    /// True when the rule captured the algorithm name in the source.
    pub names_algorithm: bool,
}

/// One proven key: the finding with the size, and the findings that name its algorithm.
struct Proof {
    size_finding: usize,
    bits: u32,
    named: Vec<usize>,
}

/// The source of a file, as far as a proof needs it.
pub(super) struct Code<'a, 'tree> {
    pub root: Node<'tree>,
    pub source: &'a [u8],
    pub constants: &'a Constants<'tree>,
}

/// What the file offers as proof.
struct Scope<'a, 'tree> {
    findings: &'a [RawFinding],
    sites: &'a [Site<'tree>],
    root: Node<'tree>,
    source: &'a [u8],
    constants: &'a Constants<'tree>,
}

/// Joins the sizes of `findings` to their algorithms.
pub(super) fn bind<'tree>(
    language: SourceLanguage,
    findings: &mut [RawFinding],
    sites: &[Site<'tree>],
    code: &Code<'_, 'tree>,
) {
    let scope = Scope {
        findings,
        sites,
        root: code.root,
        source: code.source,
        constants: code.constants,
    };
    let measured = sites
        .iter()
        .filter(|site| is_size(&scope.findings[site.finding]));
    let (proofs, stated) = if language == SourceLanguage::Java {
        (java_generator::proofs(&scope, measured), Vec::new())
    } else {
        let stated = same_call::stated_sizes(&scope, measured);
        let proofs = same_call::proofs(&scope, &stated);
        let stated = stated.iter().map(|(site, bits)| (site.finding, *bits));
        (proofs, stated.collect::<Vec<_>>())
    };
    // A size the call states is the finding's own, joined to an algorithm or not.
    for (finding, bits) in stated {
        findings[finding].key_size = Some(bits);
    }
    for proof in proofs {
        join(findings, &proof);
    }
}

/// True for a finding of a key length rule that captured a size.
fn is_size(finding: &RawFinding) -> bool {
    finding.rule.anti_pattern == Some(AntiPattern::HardcodedKeyLength) && finding.key_size.is_some()
}

/// The sites that name an algorithm and satisfy `at`, when they all name the same one.
fn partners(scope: &Scope<'_, '_>, at: impl Fn(Node<'_>) -> bool) -> Option<Vec<usize>> {
    let named: Vec<usize> = scope
        .sites
        .iter()
        .filter(|site| site.names_algorithm && at(site.node))
        .map(|site| site.finding)
        .filter(|&index| scope.findings[index].asset == AssetKind::Algorithm)
        .collect();
    let first = &scope.findings[*named.first()?].algorithm;
    named
        .iter()
        .all(|&index| scope.findings[index].algorithm == *first)
        .then_some(named)
}

/// The algorithm, primitive and vulnerable family a key has.
struct Key {
    algorithm: String,
    primitive: Option<Primitive>,
    family: Option<Family>,
}

fn join(findings: &mut [RawFinding], proof: &Proof) {
    let Some(&first) = proof.named.first() else {
        return;
    };
    let vulnerable = proof
        .named
        .iter()
        .map(|&index| &findings[index])
        .find(|finding| finding.rule.pqc == Pqc::Vulnerable);
    let key = Key {
        algorithm: findings[first].algorithm.clone(),
        primitive: findings[first].primitive,
        family: vulnerable.and_then(|finding| finding.family),
    };
    for &index in &proof.named {
        findings[index].key_size = Some(proof.bits);
        findings[index].size_is_own = false;
    }
    let size = &mut findings[proof.size_finding];
    size.algorithm = key.algorithm;
    size.primitive = key.primitive;
    size.key_family = key.family;
    size.key_size = Some(proof.bits);
}
