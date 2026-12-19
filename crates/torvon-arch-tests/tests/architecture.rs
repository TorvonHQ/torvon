//! Architecture tests: the dependency graph IS the architecture.
//!
//! These tests fail the build when a workspace crate depends on something it
//! must not. To add a crate, you must add it to `ALLOWED` on purpose.

use cargo_metadata::{CargoOpt, DependencyKind, Metadata, MetadataCommand};
use std::collections::{BTreeMap, BTreeSet};
use torvon_arch_tests::forbidden_graph::{find_forbidden, DependencyGraph};

/// Allowed internal dependencies per crate (normal and build deps only).
/// Layering, lowest first: cbom, vfs -> rules -> detect -> report -> scan.
const ALLOWED: &[(&str, &[&str])] = &[
    ("torvon-cbom", &[]),
    ("torvon-vfs", &[]),
    ("torvon-rules", &["torvon-cbom"]),
    (
        "torvon-detect",
        &["torvon-cbom", "torvon-vfs", "torvon-rules"],
    ),
    ("torvon-endpoint", &["torvon-cbom"]),
    (
        "torvon-report",
        &[
            "torvon-cbom",
            "torvon-rules",
            "torvon-detect",
            "torvon-endpoint",
        ],
    ),
    (
        "torvon-scan",
        &[
            "torvon-cbom",
            "torvon-vfs",
            "torvon-rules",
            "torvon-detect",
            "torvon-report",
            "torvon-endpoint",
            "torvon-net",
        ],
    ),
    ("torvon-net", &["torvon-endpoint"]),
    ("torvon-arch-tests", &[]),
];

/// Crates that must never appear anywhere in the resolved dependency graph:
/// the CLI is read-only and makes zero network calls.
// Keep in step with the `deny` list in `deny.toml` (cargo-deny is the second line of defense).
const FORBIDDEN_EXTERNAL: &[&str] = &[
    "reqwest",
    "hyper",
    "ureq",
    "isahc",
    "surf",
    "attohttpc",
    "curl",
    "openssl-sys",
    "native-tls",
    "rustls",
    "tokio-native-tls",
    "socket2",
    "trust-dns-resolver",
    "hickory-resolver",
    "openssl",
    "h2",
    "hyper-util",
    "hyper-tls",
    "hyper-rustls",
    "tokio-rustls",
    "rustls-pemfile",
    "quinn",
];

/// The crates whose dependency graphs must stay free of network libraries. `torvon-net` is the one
/// crate allowed to use them, and only the composing crate `torvon-scan` may depend on it, so the
/// repository scan layers can never reach network code. `torvon-scan` leaves this list when it
/// starts depending on `torvon-net`; its repository path is then guarded by the source-level test.
const NETWORK_FREE_ROOTS: &[&str] = &[
    "torvon-cbom",
    "torvon-vfs",
    "torvon-rules",
    "torvon-detect",
    "torvon-report",
    "torvon-endpoint",
];

fn allowed_map() -> BTreeMap<&'static str, BTreeSet<&'static str>> {
    ALLOWED
        .iter()
        .map(|(k, v)| (*k, v.iter().copied().collect()))
        .collect()
}

#[test]
fn every_workspace_crate_is_declared() {
    let meta = MetadataCommand::new().exec().expect("cargo metadata");
    let allowed = allowed_map();
    let ws: BTreeSet<String> = meta
        .workspace_packages()
        .iter()
        .map(|p| p.name.clone())
        .collect();
    for name in &ws {
        assert!(
            allowed.contains_key(name.as_str()),
            "crate `{name}` is not declared in ALLOWED: decide its layer and add it on purpose"
        );
    }
    for name in allowed.keys() {
        assert!(
            ws.contains(*name),
            "ALLOWED lists `{name}` but it is not in the workspace"
        );
    }
}

#[test]
fn internal_dependencies_respect_layering() {
    let meta = MetadataCommand::new().exec().expect("cargo metadata");
    let allowed = allowed_map();
    let internal: BTreeSet<String> = meta
        .workspace_packages()
        .iter()
        .map(|p| p.name.clone())
        .collect();
    let mut violations = Vec::new();
    for pkg in meta.workspace_packages() {
        let Some(ok) = allowed.get(pkg.name.as_str()) else {
            continue;
        };
        for dep in &pkg.dependencies {
            if dep.kind == DependencyKind::Development {
                continue;
            }
            if internal.contains(&dep.name) && !ok.contains(dep.name.as_str()) {
                violations.push(format!("{} -> {} (forbidden)", pkg.name, dep.name));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "layering violations:\n{}",
        violations.join("\n")
    );
}

/// The resolved graph of normal and build dependencies, by package name.
///
/// Fails closed: a missing resolve section or an unknown package is an error, never an empty graph.
fn resolved_graph(meta: &Metadata) -> Result<DependencyGraph, String> {
    let names: BTreeMap<_, _> = meta
        .packages
        .iter()
        .map(|package| (&package.id, package.name.as_str()))
        .collect();
    let resolve = meta
        .resolve
        .as_ref()
        .ok_or("cargo metadata returned no resolved dependency graph")?;
    let mut graph = DependencyGraph::new();
    for node in &resolve.nodes {
        let from = names
            .get(&node.id)
            .ok_or("a resolved node has no package")?;
        for dep in &node.deps {
            let used_outside_tests = dep
                .dep_kinds
                .iter()
                .any(|info| info.kind != DependencyKind::Development);
            if !used_outside_tests {
                continue;
            }
            let to = names.get(&dep.pkg).ok_or("a dependency has no package")?;
            graph.add_edge(from, to);
        }
    }
    Ok(graph)
}

#[test]
fn network_free_roots_have_no_network_library() {
    let meta = MetadataCommand::new()
        .features(CargoOpt::AllFeatures)
        .exec()
        .expect("cargo metadata");
    let graph = resolved_graph(&meta).expect("resolved graph");
    let mut lines = Vec::new();
    for root in NETWORK_FREE_ROOTS {
        assert!(
            graph.has_dependencies(root),
            "the graph does not contain {root}: the gate would check nothing"
        );
        let hits = find_forbidden(&graph, root, FORBIDDEN_EXTERNAL);
        println!(
            "network gate: root {root}, {} crates checked, {} forbidden names, {} found",
            graph.crate_count(),
            FORBIDDEN_EXTERNAL.len(),
            hits.len()
        );
        lines.extend(hits.iter().map(ToString::to_string));
    }
    assert!(
        lines.is_empty(),
        "network-capable crates reach a network-free crate:\n{}",
        lines.join("\n")
    );
}

#[test]
fn only_torvon_net_depends_on_a_network_library_directly() {
    let meta = MetadataCommand::new().exec().expect("cargo metadata");
    let hits: Vec<String> = meta
        .workspace_packages()
        .iter()
        .filter(|pkg| pkg.name.as_str() != "torvon-net")
        .flat_map(|pkg| {
            pkg.dependencies
                .iter()
                .filter(|dep| dep.kind != DependencyKind::Development)
                .filter(|dep| FORBIDDEN_EXTERNAL.contains(&dep.name.as_str()))
                .map(move |dep| format!("{} -> {}", pkg.name, dep.name))
        })
        .collect();
    assert!(hits.is_empty(), "direct network dependencies: {hits:?}");
}
