//! The imports of one file, as the import gate of a rule reads them.
//!
//! The helper patterns of TypeScript and JavaScript capture each import source, with the local
//! name it binds when it binds one; the engine collects them here while the query runs. The
//! text comes from the scanned file, so every entry is bounded and each module is kept once.

use std::collections::HashMap;

/// Longest import source kept, in bytes: an npm name is at most 214 characters, and a subpath
/// adds a little. A longer string is not a package import and is ignored.
pub const MAX_IMPORT_SOURCE_BYTES: usize = 512;

/// Longest local name kept, in bytes.
pub const MAX_BINDING_BYTES: usize = 256;

/// Most modules and bindings kept for one file; later imports are not recorded.
const MAX_ENTRIES: usize = 4096;

/// The modules one file imports, and the local names its imports bind.
#[derive(Debug, Default)]
pub struct ImportSet {
    modules: Vec<String>,
    module_index: HashMap<String, usize>,
    /// Local name, then the indices in `modules` of the imports that bind it.
    bindings: HashMap<String, Vec<usize>>,
    entries: usize,
}

impl ImportSet {
    /// Records an import of `module`, binding `binding` when it binds a name. A Node built-in
    /// written `node:<name>` is the same module as `<name>` and is recorded as `<name>`. Text
    /// over the limits, and anything past the entry limit, is ignored.
    pub fn add(&mut self, module: &str, binding: Option<&str>) {
        let module = module.strip_prefix("node:").unwrap_or(module);
        if module.len() > MAX_IMPORT_SOURCE_BYTES || self.entries >= MAX_ENTRIES {
            return;
        }
        let index = if let Some(index) = self.module_index.get(module) {
            *index
        } else {
            self.entries += 1;
            self.modules.push(module.to_string());
            self.module_index
                .insert(module.to_string(), self.modules.len() - 1);
            self.modules.len() - 1
        };
        if let Some(name) = binding.filter(|name| name.len() <= MAX_BINDING_BYTES) {
            let modules = self.bindings.entry(name.to_string()).or_default();
            if !modules.contains(&index) {
                self.entries += 1;
                modules.push(index);
            }
        }
    }
}

impl ImportSet {
    /// True when a rule that lists `rule_imports` may run on this file: it lists none, or the
    /// file imports one of them or a path under one of them.
    #[must_use]
    pub fn admits(&self, rule_imports: &[String]) -> bool {
        rule_imports.is_empty()
            || self
                .modules
                .iter()
                .any(|module| listed(rule_imports, module))
    }

    /// True when `name` is a local name that only imports of modules outside `rule_imports`
    /// bind: a call on it is on another library's object, so the rule's hit is dropped.
    #[must_use]
    pub fn binds_only_elsewhere(&self, rule_imports: &[String], name: &str) -> bool {
        self.bindings.get(name).is_some_and(|indices| {
            indices.iter().all(|index| {
                self.modules
                    .get(*index)
                    .is_some_and(|module| !listed(rule_imports, module))
            })
        })
    }
}

fn listed(rule_imports: &[String], module: &str) -> bool {
    rule_imports.iter().any(|wanted| {
        module == wanted
            || module
                .strip_prefix(wanted.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

#[cfg(test)]
mod tests {
    use super::{ImportSet, MAX_IMPORT_SOURCE_BYTES};

    fn wanted(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    fn set(entries: &[(&str, Option<&str>)]) -> ImportSet {
        let mut imports = ImportSet::default();
        for (module, binding) in entries {
            imports.add(module, *binding);
        }
        imports
    }

    #[test]
    fn a_node_built_in_with_or_without_its_prefix_is_one_module() {
        let rule = wanted(&["crypto"]);
        assert!(set(&[("node:crypto", None)]).admits(&rule));
        assert!(set(&[("crypto", None)]).admits(&rule));
        let imports = set(&[
            ("node:crypto", Some("encapsulate")),
            ("./envelope", Some("seal")),
        ]);
        assert!(!imports.binds_only_elsewhere(&rule, "encapsulate"));
        assert!(imports.binds_only_elsewhere(&rule, "seal"));
    }

    #[test]
    fn a_rule_without_imports_runs_everywhere() {
        assert!(ImportSet::default().admits(&[]));
    }

    #[test]
    fn a_listed_package_or_a_path_under_it_allows_the_rule() {
        let rule = wanted(&["@noble/curves", "node-forge"]);
        assert!(set(&[("node-forge", None)]).admits(&rule));
        assert!(set(&[("@noble/curves/ed25519.js", None)]).admits(&rule));
        assert!(!set(&[("@noble/curves-extra", None)]).admits(&rule));
        assert!(!set(&[("forge", None)]).admits(&rule));
        assert!(!ImportSet::default().admits(&rule));
    }

    #[test]
    fn only_a_name_bound_by_another_module_is_foreign() {
        let rule = wanted(&["node-forge"]);
        let imports = set(&[
            ("node-forge", Some("forge")),
            ("jsonwebtoken", Some("jwt")),
            ("node-forge/lib/pki", Some("pki")),
        ]);
        assert!(imports.binds_only_elsewhere(&rule, "jwt"));
        assert!(!imports.binds_only_elsewhere(&rule, "forge"));
        assert!(!imports.binds_only_elsewhere(&rule, "pki"));
        assert!(!imports.binds_only_elsewhere(&rule, "privateKey"));
    }

    #[test]
    fn a_name_bound_by_a_listed_module_too_is_not_foreign() {
        let rule = wanted(&["node-forge"]);
        let imports = set(&[("other", Some("x")), ("node-forge", Some("x"))]);
        assert!(!imports.binds_only_elsewhere(&rule, "x"));
    }

    #[test]
    fn a_long_source_is_ignored_and_a_module_is_kept_once() {
        let long = "a".repeat(MAX_IMPORT_SOURCE_BYTES + 1);
        let imports = set(&[(long.as_str(), Some("x"))]);
        assert!(imports.modules.is_empty() && imports.bindings.is_empty());
        let mut many = ImportSet::default();
        for _ in 0..1000 {
            many.add("node-forge", Some("a"));
        }
        assert_eq!((many.modules.len(), many.entries), (1, 2));
    }

    #[test]
    fn entries_past_the_limit_are_not_recorded() {
        let mut imports = ImportSet::default();
        for n in 0..10_000 {
            imports.add(&format!("m{n}"), None);
        }
        assert_eq!(imports.modules.len(), 4096);
    }
}
