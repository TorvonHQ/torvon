//! Which sent certificates lead up from the leaf (FR-003). Names and key identifiers link them;
//! no signature is checked. It is read here because the bytes are dropped after the tally.

use x509_parser::prelude::{FromDer, ParsedExtension, X509Certificate};

use crate::probe::CertificateBytes;

/// The most certificates of a chain that are read.
pub(crate) const MAX_CHAIN: usize = 16;

/// One certificate reached from the leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainStep {
    /// Position in the chain that was sent; `0` is the leaf.
    pub position: usize,
    /// Whether it may have signed the leaf.
    pub signs_leaf: bool,
    /// Whether its issuer name is its own subject name.
    pub self_issued: bool,
    /// Whether a certificate that may have signed it was sent.
    pub signer_sent: bool,
}

/// The certificates reached from the leaf, leaf first, each once. Empty without a readable leaf.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChainPath {
    /// The certificates of the path.
    pub steps: Vec<ChainStep>,
}

/// What links one certificate to another. Names are kept as encoded.
struct Link<'a> {
    der: &'a [u8],
    subject: &'a [u8],
    issuer: &'a [u8],
    subject_key: Option<&'a [u8]>,
    authority_key: Option<&'a [u8]>,
}

impl<'a> Link<'a> {
    fn read(der: &'a [u8]) -> Option<Self> {
        let (_, certificate) = X509Certificate::from_der(der).ok()?;
        let mut link = Self {
            der,
            subject: certificate.tbs_certificate.subject.as_raw(),
            issuer: certificate.tbs_certificate.issuer.as_raw(),
            subject_key: None,
            authority_key: None,
        };
        for extension in certificate.iter_extensions() {
            match extension.parsed_extension() {
                ParsedExtension::SubjectKeyIdentifier(id) => link.subject_key = Some(id.0),
                ParsedExtension::AuthorityKeyIdentifier(id) => {
                    link.authority_key = id.key_identifier.as_ref().map(|key| key.0);
                }
                _ => {}
            }
        }
        Some(link)
    }

    fn self_issued(&self) -> bool {
        self.subject == self.issuer
    }

    /// Whether `signer` may have signed this certificate. Without both key identifiers the
    /// names alone decide.
    fn is_signed_by(&self, signer: &Link<'_>) -> bool {
        let same_key = match (self.authority_key, signer.subject_key) {
            (Some(wanted), Some(offered)) => wanted == offered,
            _ => true,
        };
        self.issuer == signer.subject && same_key
    }
}

/// The positions of the sent certificates, other than copies of the leaf, that sign `child`.
fn signers(links: &[Option<Link<'_>>], child: &Link<'_>, leaf: &Link<'_>) -> Vec<usize> {
    let signs = |link: &Link<'_>| link.der != leaf.der && child.is_signed_by(link);
    links
        .iter()
        .enumerate()
        .filter(|(_, link)| link.as_ref().is_some_and(signs))
        .map(|(position, _)| position)
        .collect()
}

/// Walks the chain up from its first certificate.
pub fn chain_path(chain: &[CertificateBytes]) -> ChainPath {
    let links: Vec<Option<Link<'_>>> = chain
        .iter()
        .take(MAX_CHAIN)
        .map(|der| Link::read(der.as_slice()))
        .collect();
    let Some(Some(leaf)) = links.first() else {
        return ChainPath::default();
    };
    let mut reached = vec![0];
    let mut steps = Vec::new();
    while let Some(&position) = reached.get(steps.len()) {
        let Some(Some(link)) = links.get(position) else {
            break;
        };
        // A self-issued certificate ends its branch.
        let above = if link.self_issued() {
            Vec::new()
        } else {
            signers(&links, link, leaf)
        };
        steps.push(ChainStep {
            position,
            signs_leaf: position != 0 && leaf.is_signed_by(link),
            self_issued: link.self_issued(),
            signer_sent: !above.is_empty(),
        });
        for signer in above {
            if !reached.contains(&signer) {
                reached.push(signer);
            }
        }
    }
    ChainPath { steps }
}
