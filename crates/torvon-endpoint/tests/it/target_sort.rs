//! FR-021: targets are sorted by host, port and server name, and a target given twice is one.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_endpoint::{parse_target, sort_targets, Target, TargetOrigin};

fn target(text: &str, index: usize) -> Target {
    parse_target(text, TargetOrigin::Argument(index)).expect("a valid target")
}

fn labels(targets: &[Target]) -> Vec<String> {
    targets.iter().map(Target::host_port).collect()
}

#[test]
fn targets_are_sorted_by_host_then_port() {
    let sorted = sort_targets(vec![
        target("b.example", 0),
        target("a.example:8443", 1),
        target("a.example", 2),
    ]);
    assert_eq!(
        labels(&sorted),
        ["a.example:443", "a.example:8443", "b.example:443"]
    );
}

#[test]
fn the_same_host_and_port_with_different_server_names_stay_apart_in_name_order() {
    let a = target("192.0.2.1", 0).with_sni("b.example").expect("name");
    let b = target("192.0.2.1", 1).with_sni("a.example").expect("name");
    let c = target("192.0.2.1", 2);
    let sorted = sort_targets(vec![a, b, c]);
    let names: Vec<Option<&str>> = sorted.iter().map(Target::effective_sni).collect();
    assert_eq!(names, [None, Some("a.example"), Some("b.example")]);
}

#[test]
fn a_target_given_twice_is_kept_once_with_its_first_origin() {
    let sorted = sort_targets(vec![
        target("a.example", 0),
        target("A.EXAMPLE:443", 1),
        target("https://a.example/", 2),
    ]);
    assert_eq!(sorted.len(), 1);
    assert_eq!(sorted[0].origin(), &TargetOrigin::Argument(0));
}

#[test]
fn an_explicit_server_name_equal_to_the_host_is_the_same_target() {
    let named = target("a.example", 1).with_sni("a.example").expect("name");
    let sorted = sort_targets(vec![target("a.example", 0), named]);
    assert_eq!(sorted.len(), 1);
}

#[test]
fn the_order_does_not_depend_on_the_input_order() {
    let one = sort_targets(vec![target("c.example", 0), target("a.example", 1)]);
    let two = sort_targets(vec![target("a.example", 0), target("c.example", 1)]);
    assert_eq!(labels(&one), labels(&two));
}
