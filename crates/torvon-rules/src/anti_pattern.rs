//! The closed list of the 12 anti-patterns.
//!
//! Only the ids live here. Each one's severity is held by the repository test
//! `catalogue_parity`, independently of the rule files, so a rule cannot quietly
//! change what the table says.

use crate::text_enum::text_enum;

text_enum! {
    /// A cryptographic choice fixed in place, which makes it hard to change later.
    AntiPattern {
        /// A protocol version chosen as a string literal.
        HardcodedProtocolChoice => "hardcoded-protocol-choice",
        /// A fixed cipher suite array on an SSL or TLS object.
        HardcodedCiphersuiteChoice => "hardcoded-ciphersuite-choice",
        /// A certificate embedded in a source file.
        HardcodedCertificate => "hardcoded-certificate",
        /// A private key embedded in a source file.
        HardcodedPrivateKey => "hardcoded-private-key",
        /// Protocols or cipher suites set on an SSL object with a literal.
        ProtocolOrCiphersuitesSetOnSslObject => "protocol-or-ciphersuites-set-on-ssl-object",
        /// An algorithm name fixed in a crypto context.
        HardcodedAlgorithmChoice => "hardcoded-algorithm-choice",
        /// A key length fixed in code.
        HardcodedKeyLength => "hardcoded-key-length",
        /// An algorithm-specific parameter fixed in code.
        HardcodedAlgorithmParameter => "hardcoded-algorithm-parameter",
        /// The security context replaced as the system default.
        SecurityContextSetAsSystemDefault => "security-context-set-as-system-default",
        /// Security properties edited from code.
        SecurityPropertiesEditedInCode => "security-properties-edited-in-code",
        /// The providers list edited from code.
        SecurityProvidersEditedInCode => "security-providers-edited-in-code",
        /// A provider fixed by name in `getInstance()`.
        HardcodedProviderName => "hardcoded-provider-name",
    }
}

impl AntiPattern {
    /// True for the two anti-patterns whose matches are secrets: a finding must never
    /// carry any part of what was matched.
    #[must_use]
    pub const fn is_secret(self) -> bool {
        matches!(self, Self::HardcodedCertificate | Self::HardcodedPrivateKey)
    }

    /// True for the two generic anti-patterns that say "this call fixes a choice in code":
    /// when a more specific rule matches the same call, the specific rule wins and the
    /// generic one stays silent.
    #[must_use]
    pub const fn yields_to_specific_rule(self) -> bool {
        matches!(
            self,
            Self::HardcodedAlgorithmChoice | Self::HardcodedAlgorithmParameter
        )
    }
}

#[cfg(test)]
mod tests {
    use super::AntiPattern;

    #[test]
    fn only_the_two_generic_anti_patterns_yield_to_a_specific_rule() {
        let yielding: Vec<_> = AntiPattern::ALL
            .iter()
            .filter(|a| a.yields_to_specific_rule())
            .map(|a| a.as_str())
            .collect();
        assert_eq!(
            yielding,
            [
                "hardcoded-algorithm-choice",
                "hardcoded-algorithm-parameter"
            ]
        );
    }

    #[test]
    fn there_are_twelve_and_each_round_trips() {
        assert_eq!(AntiPattern::ALL.len(), 12);
        for value in AntiPattern::ALL {
            assert_eq!(AntiPattern::parse(value.as_str()), Some(*value));
        }
    }

    #[test]
    fn only_the_certificate_and_the_private_key_are_secrets() {
        let secrets: Vec<_> = AntiPattern::ALL
            .iter()
            .filter(|value| value.is_secret())
            .map(|value| value.as_str())
            .collect();
        assert_eq!(secrets, ["hardcoded-certificate", "hardcoded-private-key"]);
    }

    #[test]
    fn an_unknown_text_is_not_an_anti_pattern() {
        assert_eq!(AntiPattern::parse("Hardcoded-Key-Length"), None);
        assert_eq!(AntiPattern::parse(""), None);
    }
}
