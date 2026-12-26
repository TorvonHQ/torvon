//! `[[tls_policy]]`: what one named TLS policy of a provider permits. Data only.

use toml::Table;

use crate::rule_fields::{Presence, Reader};
use crate::rule_limits::{MAX_ID_CHARS, MAX_TEXT_CHARS};
use crate::rule_problem::{ProblemKind, RuleProblem};
use crate::rule_text::RawRule;
use crate::text_enum::text_enum;

const FIELDS: [&str; 8] = [
    "set",
    "provider",
    "name",
    "min_version",
    "rsa_key_exchange",
    "mlkem",
    "source",
    "read",
];

text_enum! {
    /// The lowest TLS version a policy permits.
    TlsVersion {
        /// TLS 1.0.
        V1_0 => "1.0",
        /// TLS 1.1.
        V1_1 => "1.1",
        /// TLS 1.2.
        V1_2 => "1.2",
        /// TLS 1.3.
        V1_3 => "1.3",
    }
}

text_enum! {
    /// Which ML-KEM groups a policy permits.
    MlKem {
        /// None.
        None => "none",
        /// A hybrid group.
        Hybrid => "hybrid",
        /// ML-KEM and no hybrid group.
        Pure => "pure",
    }
}

/// One named policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsPolicy {
    /// The provider of the declarations that look it up.
    pub provider: String,
    /// The set of names of the provider it belongs to, so that one product's policy is not
    /// accepted by another's argument.
    pub set: Option<String>,
    /// The full policy name.
    pub name: String,
    /// The lowest version it permits.
    pub min_version: TlsVersion,
    /// True when it permits RSA key exchange.
    pub rsa_key_exchange: bool,
    /// Its ML-KEM class.
    pub mlkem: MlKem,
}

/// Builds the policy, or returns every problem found in it.
pub(crate) fn build_tls_policy(source: &str, raw: &RawRule) -> Result<TlsPolicy, Vec<RuleProblem>> {
    let mut reader = Reader {
        source,
        label: format!("tls_policy #{}", raw.position),
        line: raw.line,
        prefix: "",
        problems: Vec::new(),
    };
    match reader.tls_policy(&raw.table) {
        Some(found) if reader.problems.is_empty() => Ok(found),
        _ => Err(reader.problems),
    }
}

impl Reader<'_> {
    fn tls_policy(&mut self, table: &Table) -> Option<TlsPolicy> {
        self.refuse_unknown(table, &FIELDS);
        let provider = self.name(table, "provider", Presence::Required);
        let set = self.name(table, "set", Presence::Optional);
        let name = self.text(table, "name", MAX_ID_CHARS, Presence::Required);
        let min_version = self.choice::<TlsVersion>(table, "min_version", Presence::Required);
        if !table.contains_key("rsa_key_exchange") {
            self.flag("rsa_key_exchange", ProblemKind::MissingField, "missing");
        }
        let rsa_key_exchange = self.boolean(table, "rsa_key_exchange");
        let mlkem = self.choice::<MlKem>(table, "mlkem", Presence::Required);
        self.text(table, "source", MAX_TEXT_CHARS, Presence::Required);
        self.text(table, "read", MAX_ID_CHARS, Presence::Required);
        Some(TlsPolicy {
            provider: provider?,
            set,
            name: name?,
            min_version: min_version?,
            rsa_key_exchange: rsa_key_exchange?,
            mlkem: mlkem?,
        })
    }
}
