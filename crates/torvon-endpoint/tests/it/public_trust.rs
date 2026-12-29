//! Public trust, read from the certificate policies of the leaf (FR-002).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::der;

use torvon_endpoint::{public_trust, CertificateBytes, PublicTrust};

fn trust(leaf: Vec<u8>) -> PublicTrust {
    public_trust(&[CertificateBytes::new(leaf)])
}

#[test]
fn each_reserved_tls_policy_indicates_public_trust_wherever_it_is_listed() {
    for policy in [
        "2.23.140.1.2.1",
        "2.23.140.1.2.2",
        "2.23.140.1.2.3",
        "2.23.140.1.1",
    ] {
        let alone = trust(der::self_signed_leaf(&[policy]));
        assert_eq!(alone, PublicTrust::Indicated, "{policy}");
        let second = trust(der::self_signed_leaf(&["1.3.6.1.4.1.99999.1", policy]));
        assert_eq!(second, PublicTrust::Indicated, "{policy} second");
    }
}

#[test]
fn any_other_policy_or_none_indicates_nothing() {
    for policies in [
        &[][..],
        &["2.23.140.1.2"],
        &["2.23.140.1.3"],
        &["1.3.6.1.4.1.99999.1"],
    ] {
        let found = trust(der::self_signed_leaf(policies));
        assert_eq!(found, PublicTrust::NotIndicated, "{policies:?}");
    }
    assert_eq!(trust(b"junk".to_vec()), PublicTrust::NotIndicated);
    assert_eq!(public_trust(&[]), PublicTrust::NotIndicated);
    assert_eq!(PublicTrust::NotIndicated.as_str(), "not-indicated");
    assert_eq!(PublicTrust::Indicated.as_str(), "indicated");
}

#[test]
fn only_the_policies_of_the_leaf_count() {
    let leaf = der::self_signed_leaf(&[]);
    let above = der::self_signed_leaf(&["2.23.140.1.2.1"]);
    let chain = [CertificateBytes::new(leaf), CertificateBytes::new(above)];
    assert_eq!(public_trust(&chain), PublicTrust::NotIndicated);
}
