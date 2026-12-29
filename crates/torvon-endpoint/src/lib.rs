//! torvon-endpoint: what a scan of a TLS endpoint means. Targets, probe results, the key exchange
//! taxonomy, the terminator table and the mapping to CBOM findings. It opens no socket: the probes
//! it needs are traits that `torvon-net` implements.

mod certificate_finding;
mod certificate_findings;
mod certificate_info;
mod chain_path;
mod chain_verdict;
mod data_error;
mod finding_text;
mod first_reply;
mod groups_load;
mod leaf_key_finding;
mod not_measured;
mod oid_table;
mod p256_ca;
mod p256_finding;
mod probe;
mod probe_answer;
mod probe_plan;
mod probe_result;
mod probe_tally;
mod progress;
mod public_trust;
mod resolver;
mod sanitise;
mod target;
mod target_file;
mod target_findings;
mod target_run;
mod target_sort;
mod taxonomy;
mod taxonomy_load;
mod terminator;
mod terminator_rules;
mod to_cbom;
mod to_cbom_cert;
mod transport_failure;
mod trust;
mod weak_certificate;

pub use certificate_finding::{About, CertificateFinding};
pub use certificate_findings::certificate_findings;
pub use certificate_info::{certificate_info, CertificateInfo};
pub use chain_path::{chain_path, ChainPath, ChainStep};
pub use data_error::DataError;
pub use first_reply::{Ended, FirstReplyProbe, LegacyOffer, LegacyReply, LegacyRequest};
pub use groups_load::{builtin_groups, parse_groups, Group, GroupClass, GroupTable, ProbeKind};
pub use leaf_key_finding::certificate_class;
pub use not_measured::not_probed;
pub use p256_ca::{issuer_position, p256_ca, P256Ca, P256Evidence, P256Result};
pub use probe::{
    CertificateBytes, ConnectFailure, HandshakeProbe, Outcome, ProbeRequest, TlsVersion,
};
pub use probe_answer::ProbeAnswer;
pub use probe_plan::{Position, Scanner};
pub use probe_result::{
    Acceptance, Behaviour, ChainValidation, GroupAnswer, ProbeResult, TargetStatus,
    ValidationFailure,
};
pub use progress::{FinishedTarget, NoProbeProgress, ProbeProgress, ProbeStep};
pub use public_trust::{public_trust, PublicTrust};
pub use resolver::{sorted_addresses, ResolveError, Resolver};
pub use sanitise::{sanitise, MAX_TEXT_CHARS};
pub use target::{parse_target, SniChoice, Target, TargetError, TargetOrigin};
pub use target_file::parse_target_file;
pub use target_findings::{findings_of, TargetFindings};
pub use target_run::TargetRunner;
pub use target_sort::sort_targets;
pub use taxonomy::{classify, Classification, MLKEM_NOT_NEGOTIATED};
pub use taxonomy_load::{builtin_taxonomy, parse_taxonomy, Reference, Taxonomy, TaxonomyClass};
pub use terminator::{identify_terminator, Terminator};
pub use terminator_rules::{builtin_providers, parse_providers, Providers, TerminatorKind};
pub use to_cbom::{acceptance_text, answer_text, to_cbom};
pub use trust::TrustSource;
