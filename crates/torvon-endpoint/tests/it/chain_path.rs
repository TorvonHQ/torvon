//! The chain linked from the leaf by names and key identifiers (FR-003).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::der;

use der::Ca;
use rcgen::{PKCS_ECDSA_P256_SHA256 as P256, PKCS_ECDSA_P384_SHA384 as P384};
use torvon_endpoint::{chain_path, CertificateBytes, ChainPath};

fn path(chain: &[&[u8]]) -> ChainPath {
    let sent: Vec<CertificateBytes> = chain
        .iter()
        .map(|der| CertificateBytes::new(der.to_vec()))
        .collect();
    chain_path(&sent)
}

fn positions(path: &ChainPath) -> Vec<usize> {
    path.steps.iter().map(|step| step.position).collect()
}

#[test]
fn a_leaf_and_its_intermediate_are_linked() {
    let root = Ca::root("Root", &P384);
    let ca = root.intermediate("Issuing CA", &P256);
    let found = path(&[&ca.leaf(&[]), &ca.der]);
    assert_eq!(positions(&found), [0, 1]);
    let (leaf, issuer) = (&found.steps[0], &found.steps[1]);
    assert!(leaf.signer_sent && !leaf.signs_leaf && !leaf.self_issued);
    assert!(issuer.signs_leaf && !issuer.signer_sent && !issuer.self_issued);
}

#[test]
fn an_intermediate_that_was_not_sent_leaves_the_signer_missing() {
    let ca = Ca::root("Root", &P384);
    let found = path(&[&ca.leaf(&[])]);
    assert_eq!(positions(&found), [0]);
    assert!(!found.steps[0].signer_sent);
}

#[test]
fn a_sent_root_is_self_issued() {
    let root = Ca::root("Root", &P384);
    let ca = root.intermediate("Issuing CA", &P384);
    let found = path(&[&ca.leaf(&[]), &ca.der, &root.der]);
    assert_eq!(positions(&found), [0, 1, 2]);
    assert!(found.steps[1].signer_sent);
    assert!(found.steps[2].self_issued && !found.steps[2].signs_leaf);
}

#[test]
fn a_leaf_sent_twice_and_an_unrelated_certificate_are_not_reached() {
    let ca = Ca::root("Root", &P384);
    let other = Ca::root("Unrelated", &P256);
    let leaf = ca.leaf(&[]);
    let found = path(&[&leaf, &leaf, &other.der, &ca.der]);
    assert_eq!(positions(&found), [0, 3]);
}

#[test]
fn both_certificates_of_a_cross_signed_ca_are_followed() {
    let old = Ca::root("Old Root", &P384);
    let new = Ca::root("New Root", &P384);
    let crossed = old.cross_sign(&new);
    let found = path(&[&new.leaf(&[]), &new.der, &crossed, &old.der]);
    assert_eq!(positions(&found), [0, 1, 2, 3]);
    assert!(found.steps[1].signs_leaf && found.steps[2].signs_leaf);
}

#[test]
fn a_ca_with_the_same_name_and_another_key_is_not_followed() {
    let signer = Ca::root("Same CA", &P384);
    let namesake = Ca::root("Same CA", &P256);
    let found = path(&[&signer.leaf(&[]), &namesake.der]);
    assert_eq!(positions(&found), [0]);
    assert!(!found.steps[0].signer_sent);
}

#[test]
fn without_key_identifiers_the_name_links() {
    let signer = Ca::root("Same CA", &P384);
    let namesake = Ca::root("Same CA", &P256);
    let found = path(&[&signer.leaf_without_key_identifier(), &namesake.der]);
    assert_eq!(positions(&found), [0, 1]);
}

#[test]
fn a_loop_of_two_cas_ends() {
    let first = Ca::root("First", &P384);
    let second = Ca::root("Second", &P384);
    let first_by_second = second.cross_sign(&first);
    let second_by_first = first.cross_sign(&second);
    let found = path(&[&first.leaf(&[]), &first_by_second, &second_by_first]);
    assert_eq!(positions(&found), [0, 1, 2]);
    assert!(found.steps[2].signer_sent);
}

#[test]
fn a_self_signed_leaf_stands_alone() {
    let found = path(&[&der::self_signed_leaf(&[]), &Ca::root("Root", &P256).der]);
    assert_eq!(positions(&found), [0]);
    assert!(found.steps[0].self_issued && !found.steps[0].signer_sent);
}

#[test]
fn an_unreadable_leaf_gives_an_empty_path() {
    assert!(path(&[b"junk", &Ca::root("Root", &P256).der])
        .steps
        .is_empty());
    assert!(path(&[]).steps.is_empty());
}

#[test]
fn names_that_differ_only_after_the_output_limit_do_not_link() {
    let long = "a".repeat(300);
    let signer = Ca::root(&format!("{long}1"), &P384);
    let other = Ca::root(&format!("{long}2"), &P256);
    let found = path(&[&signer.leaf_without_key_identifier(), &other.der]);
    assert_eq!(positions(&found), [0]);
}
