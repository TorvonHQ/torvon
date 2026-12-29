//! One finding about the certificates of a target, and what it is about.

use torvon_cbom::Family;

use crate::taxonomy_load::TaxonomyClass;

/// What a certificate finding is about: the line of a report that it marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum About {
    /// The key of the leaf.
    LeafKey,
    /// The key of a CA of the chain.
    CaKey,
    /// The signature on the leaf.
    LeafSignature,
    /// The chain as a whole, or a certificate above the leaf.
    Chain,
}

/// One finding about the certificates of a target.
#[derive(Debug, Clone, Copy)]
pub struct CertificateFinding<'a> {
    /// The rule.
    pub class: &'a TaxonomyClass,
    /// The position of the certificate whose component carries it.
    pub position: usize,
    /// Set when it marks the component as vulnerable to a quantum computer.
    pub family: Option<Family>,
    /// The line of a report that it marks.
    pub about: About,
}
