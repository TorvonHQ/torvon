//! Runs the declaration rules over the resources of one file, within its match and time limits.

use torvon_cbom::IncompleteReason;
use tree_sitter::Tree;

use super::blocks::{nested, overrides, read, Module, Resource};
use super::finding::{unresolved, Site, DEFAULT_NOTE, FIXED_NOTE};
use super::listener;
use super::table::{Declared, Table};
use super::value::{declared, Argument};
use crate::engine::found::FileAnalysis;
use crate::engine::language_engine::CompiledRule;
use crate::engine::{FileClock, Limits};

/// The file being evaluated and what bounds the work on it.
pub struct File<'a> {
    pub path: &'a str,
    pub tree: &'a Tree,
    pub source: &'a [u8],
    pub limits: &'a Limits,
    pub clock: &'a FileClock,
}

impl Table {
    /// Adds to `found` the findings of the resources of `file`.
    pub fn evaluate(&self, rules: &[CompiledRule], file: &File<'_>, found: &mut FileAnalysis) {
        let Some(mut module) = read(file.tree.root_node(), file.source, file.clock) else {
            found.stopped = Some(IncompleteReason::TimeLimit);
            return;
        };
        module.partial = overrides(file.path);
        let pass = Pass {
            table: self,
            rules,
            module: &module,
            path: file.path,
        };
        for resource in &module.resources {
            if file.clock.expired() {
                found.stopped = Some(IncompleteReason::TimeLimit);
                return;
            }
            for declared in self.of_type(resource.kind) {
                pass.apply(resource, declared, found);
                if found.findings.len() > file.limits.matches {
                    found.findings.truncate(file.limits.matches);
                    found.stopped = Some(IncompleteReason::MatchLimit);
                    return;
                }
            }
        }
    }

    fn of_type<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Declared> + 'a {
        self.declared
            .iter()
            .filter(move |d| d.declaration.resources.iter().any(|r| r == kind))
    }
}

/// What every resource of one file is evaluated against.
struct Pass<'a, 't, 's> {
    table: &'a Table,
    rules: &'a [CompiledRule],
    module: &'a Module<'t, 's>,
    path: &'a str,
}

impl Pass<'_, '_, '_> {
    /// One declaration on one resource.
    fn apply(&self, resource: &Resource<'_, '_>, one: &Declared, found: &mut FileAnalysis) {
        let declaration = &one.declaration;
        let (text, line, note) = match declared(self.module, resource, declaration) {
            None | Some(Argument::Absent) => return,
            Some(Argument::Unresolved(line)) => {
                return self.undetermined(resource, one, line, found);
            }
            Some(Argument::Literal { text, line }) => (text, line, None),
            Some(Argument::Default(text)) => (text, resource.line, Some(DEFAULT_NOTE)),
            Some(Argument::Forced(text)) => (text, resource.line, Some(FIXED_NOTE)),
        };
        let body = match &declaration.block {
            Some(block) => resource
                .body
                .and_then(|body| nested(body, self.module.source, block)),
            None => resource.body,
        };
        let site = Site {
            module: self.module,
            body,
            text: &text,
            line,
            note,
        };
        let mut matched = self.listening(one, &site, found);
        for reading in one.readings.iter().filter(|r| r.pattern.is_match(&text)) {
            matched = true;
            let compiled = &self.rules[reading.rule];
            if compiled.rule.files.matches(self.path) {
                found.findings.push(site.finding(compiled, reading));
            }
        }
        if !matched && !one.quiet.iter().any(|quiet| quiet.is_match(&text)) {
            self.undetermined(resource, one, line, found);
        }
    }

    /// The findings of the listener rules; false when the value names no known policy.
    fn listening(&self, one: &Declared, site: &Site<'_, '_, '_>, found: &mut FileAnalysis) -> bool {
        let Some(policy) = one.policies.iter().find(|policy| policy.name == site.text) else {
            return false;
        };
        for &(index, class) in &one.classes {
            let compiled = &self.rules[index];
            if listener::permits(policy, class) && compiled.rule.files.matches(self.path) {
                let finding = listener::finding(compiled, policy, site.line, site.note);
                found.findings.push(finding);
            }
        }
        true
    }

    fn undetermined(
        &self,
        resource: &Resource<'_, '_>,
        one: &Declared,
        line: u32,
        found: &mut FileAnalysis,
    ) {
        let Some(compiled) = self.table.unresolved.map(|index| &self.rules[index]) else {
            return;
        };
        let declaration = &one.declaration;
        // The name as the declaration spells it, not as the file does.
        let kind = declaration.resources.iter().find(|r| *r == resource.kind);
        if let Some(kind) = kind.filter(|_| compiled.rule.files.matches(self.path)) {
            let mut finding = unresolved(compiled, line, kind, &declaration.argument);
            if !one.classes.is_empty() {
                let named = finding.note.take().unwrap_or_default();
                finding.note = Some(format!("{} {named}", listener::MEASURE_NOTE));
            }
            found.findings.push(finding);
        }
    }
}
