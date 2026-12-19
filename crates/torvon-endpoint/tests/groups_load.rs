//! The group table: the nine groups of FR-007, their code points and the browser default offer.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_endpoint::{builtin_groups, parse_groups, GroupClass, ProbeKind};

const REGISTRY: &str = include_str!("fixtures/iana-tls-supported-groups.txt");

#[test]
fn all_nine_groups_are_listed_in_probe_order() {
    let table = builtin_groups().expect("the table loads");
    let names: Vec<&str> = table.groups().iter().map(|g| g.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "X25519MLKEM768",
            "SecP256r1MLKEM768",
            "SecP384r1MLKEM1024",
            "MLKEM768",
            "MLKEM1024",
            "X25519Kyber768Draft00",
            "X25519",
            "secp256r1",
            "secp384r1",
        ]
    );
}

#[test]
fn every_code_point_is_the_registry_one() {
    let registry: Vec<(u16, String)> = REGISTRY
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(" | "))
        .map(|(id, name)| (id.parse().expect("a number"), name.to_ascii_lowercase()))
        .collect();
    for group in builtin_groups().expect("the table loads").groups() {
        let entry = (group.wire_id, group.name.to_ascii_lowercase());
        assert!(registry.contains(&entry), "{entry:?}");
    }
}

#[test]
fn only_the_draft_group_waits_for_the_second_release() {
    for group in builtin_groups().expect("the table loads").groups() {
        let draft = group.class == GroupClass::Draft;
        assert_eq!(group.phase, if draft { 2 } else { 1 }, "{}", group.name);
        let probe = if draft {
            ProbeKind::FirstReply
        } else {
            ProbeKind::Rustls
        };
        assert_eq!(group.probe, probe, "{}", group.name);
    }
}

#[test]
fn the_browser_default_offer_keeps_its_order() {
    let table = builtin_groups().expect("the table loads");
    assert_eq!(
        table.browser_default(),
        ["X25519MLKEM768", "X25519", "secp256r1", "secp384r1"]
    );
}

fn table(groups: &str, default: &str) -> String {
    format!("{groups}\n[browser_default]\ngroups = [{default}]\n")
}

fn group(name: &str, wire_id: u16, extra: &str) -> String {
    format!(
        "[[group]]\nname = \"{name}\"\nwire_id = {wire_id}\nclass = \"classical\"\nphase = 1\nprobe = \"rustls\"\n{extra}"
    )
}

#[test]
fn a_malformed_table_is_refused() {
    let one = group("a", 1, "");
    assert!(parse_groups(&table(&one, "\"a\"")).is_ok());
    for bad in [
        table(&group("a", 1, "colour = 2\n"), "\"a\""),
        table(&format!("{one}{}", group("a", 2, "")), "\"a\""),
        table(&format!("{one}{}", group("b", 1, "")), "\"a\""),
        table(&one, "\"b\""),
        table(&one, ""),
    ] {
        assert!(parse_groups(&bad).is_err(), "{bad}");
    }
}
