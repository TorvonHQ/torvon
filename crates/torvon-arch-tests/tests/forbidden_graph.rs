//! The gate must fail, and name the path, on every shape of forbidden dependency.

use torvon_arch_tests::forbidden_graph::{find_forbidden, DependencyGraph};

const FORBIDDEN: &[&str] = &["reqwest", "hyper"];

fn graph(edges: &[(&str, &str)]) -> DependencyGraph {
    let mut graph = DependencyGraph::new();
    for (from, to) in edges {
        graph.add_edge(from, to);
    }
    graph
}

fn paths(graph: &DependencyGraph) -> Vec<String> {
    find_forbidden(graph, "torvon-scan", FORBIDDEN)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_clean_graph_reports_nothing() {
    let clean = graph(&[("torvon-scan", "clap"), ("clap", "serde")]);
    assert!(paths(&clean).is_empty());
}

#[test]
fn a_direct_dependency_is_named() {
    let direct = graph(&[("torvon-scan", "reqwest")]);
    assert_eq!(paths(&direct), vec!["torvon-scan -> reqwest"]);
}

#[test]
fn a_transitive_dependency_shows_the_whole_path() {
    let deep = graph(&[("torvon-scan", "a"), ("a", "b"), ("b", "reqwest")]);
    assert_eq!(paths(&deep), vec!["torvon-scan -> a -> b -> reqwest"]);
}

#[test]
fn a_dependency_through_a_build_edge_is_found_like_any_other() {
    // Build dependencies are edges of the same graph; the gate does not tell them apart.
    let build = graph(&[("torvon-scan", "build-helper"), ("build-helper", "hyper")]);
    assert_eq!(paths(&build), vec!["torvon-scan -> build-helper -> hyper"]);
}

#[test]
fn a_forbidden_crate_the_root_does_not_reach_is_not_reported() {
    let apart = graph(&[("torvon-scan", "clap"), ("other-tool", "reqwest")]);
    assert!(paths(&apart).is_empty());
}

#[test]
fn a_diamond_reports_the_crate_once() {
    let diamond = graph(&[
        ("torvon-scan", "left"),
        ("torvon-scan", "right"),
        ("left", "hyper"),
        ("right", "hyper"),
    ]);
    assert_eq!(paths(&diamond).len(), 1);
}

#[test]
fn a_cycle_ends() {
    let cyclic = graph(&[
        ("torvon-scan", "a"),
        ("a", "b"),
        ("b", "a"),
        ("b", "reqwest"),
    ]);
    assert_eq!(paths(&cyclic), vec!["torvon-scan -> a -> b -> reqwest"]);
}

#[test]
fn several_offenders_are_all_listed() {
    let both = graph(&[("torvon-scan", "reqwest"), ("torvon-scan", "hyper")]);
    assert_eq!(paths(&both).len(), 2);
}

#[test]
fn a_graph_that_does_not_know_the_root_is_detectable() {
    // The real gate asserts this, so an empty or mis-rooted graph cannot pass silently.
    let apart = graph(&[("other-tool", "reqwest")]);
    assert!(!apart.has_dependencies("torvon-scan"));
    assert!(apart.has_dependencies("other-tool"));
    assert!(!DependencyGraph::new().has_dependencies("torvon-scan"));
}

#[test]
fn the_crate_count_covers_sources_and_targets() {
    let counted = graph(&[("torvon-scan", "a"), ("a", "b")]);
    assert_eq!(counted.crate_count(), 3);
}
