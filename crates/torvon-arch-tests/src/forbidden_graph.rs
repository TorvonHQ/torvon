//! Finds forbidden crates in a dependency graph and the path that reaches each one.
//!
//! Pure: it works on a plain map, so tests can build any graph by hand.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

/// Crates that a root depends on, by crate name.
#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    edges: BTreeMap<String, BTreeSet<String>>,
}

impl DependencyGraph {
    /// An empty graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records that `from` depends on `to`.
    pub fn add_edge(&mut self, from: &str, to: &str) {
        self.edges
            .entry(from.to_string())
            .or_default()
            .insert(to.to_string());
    }

    /// Whether `name` is known to the graph as a crate that has dependencies.
    pub fn has_dependencies(&self, name: &str) -> bool {
        self.edges.get(name).is_some_and(|deps| !deps.is_empty())
    }

    /// Number of crates that appear in the graph, as a source or as a target.
    pub fn crate_count(&self) -> usize {
        let mut names: BTreeSet<&String> = self.edges.keys().collect();
        names.extend(self.edges.values().flatten());
        names.len()
    }

    fn dependencies_of(&self, name: &str) -> impl Iterator<Item = &String> {
        self.edges.get(name).into_iter().flatten()
    }
}

/// The chain of crates from the root to a forbidden crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyPath(pub Vec<String>);

impl fmt::Display for DependencyPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join(" -> "))
    }
}

/// Every forbidden crate reachable from `root`, each with one shortest path.
///
/// Each crate is visited once, so diamonds and cycles are safe. Crates not reachable
/// from `root` are never reported.
pub fn find_forbidden(
    graph: &DependencyGraph,
    root: &str,
    forbidden: &[&str],
) -> Vec<DependencyPath> {
    let mut parent: BTreeMap<&str, &str> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([root]);
    let mut queue: VecDeque<&str> = VecDeque::from([root]);
    let mut hits = Vec::new();
    while let Some(current) = queue.pop_front() {
        for next in graph.dependencies_of(current) {
            if !seen.insert(next.as_str()) {
                continue;
            }
            parent.insert(next.as_str(), current);
            if forbidden.contains(&next.as_str()) {
                hits.push(path_to(next, root, &parent));
            }
            queue.push_back(next.as_str());
        }
    }
    hits.sort_by_key(ToString::to_string);
    hits
}

fn path_to(target: &str, root: &str, parent: &BTreeMap<&str, &str>) -> DependencyPath {
    let mut chain = vec![target.to_string()];
    let mut current = target;
    while current != root {
        let Some(previous) = parent.get(current) else {
            break;
        };
        chain.push((*previous).to_string());
        current = previous;
    }
    chain.reverse();
    DependencyPath(chain)
}
