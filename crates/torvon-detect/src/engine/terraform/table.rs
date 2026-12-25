//! The declarations and value entries of the declaration rules, compiled once.

use std::sync::Arc;

use regex::{Regex, RegexBuilder};
use torvon_rules::{
    Declaration, DeclarationPattern, Pattern, PolicyClass, Rule, TlsPolicy, Usage, ValueEntry,
    SCANNER_REGEX_SIZE_LIMIT,
};

use crate::engine::engine_error::EngineError;
use crate::engine::language_engine::CompiledRule;

/// One value entry of one rule.
#[derive(Debug)]
pub struct Reading {
    /// The index of the rule among the rules of the language.
    pub rule: usize,
    /// Matches a whole value.
    pub pattern: Regex,
    pub entry: ValueEntry,
    pub usage: Option<Usage>,
    /// Reads the size from the sibling the entry names.
    pub size: Option<Regex>,
}

/// One declaration and everything that reads it.
#[derive(Debug)]
pub struct Declared {
    pub declaration: Declaration,
    /// Whole values that give no finding.
    pub quiet: Vec<Regex>,
    pub readings: Vec<Reading>,
    /// The listener rules that look its value up, by rule index.
    pub classes: Vec<(usize, PolicyClass)>,
    /// The named policies of its provider.
    pub policies: Vec<TlsPolicy>,
}

/// The compiled table of a language.
#[derive(Debug)]
pub struct Table {
    pub declared: Vec<Declared>,
    /// The rule that reports a value that could not be determined.
    pub unresolved: Option<usize>,
}

impl Table {
    /// Compiles the rules with a declaration pattern over `declarations` and `policies`.
    pub fn new(
        rules: &[CompiledRule],
        declarations: &[Declaration],
        policies: &[TlsPolicy],
    ) -> Result<Self, EngineError> {
        let mut table = Self {
            declared: Vec::new(),
            unresolved: None,
        };
        for (index, compiled) in rules.iter().enumerate() {
            let Pattern::Declaration { select, .. } = &compiled.rule.pattern else {
                continue;
            };
            match select {
                DeclarationPattern::Unresolved => table.unresolved = Some(index),
                DeclarationPattern::Values(_) => {
                    table.add(index, &compiled.rule, declarations)?;
                }
                DeclarationPattern::Policy {
                    declarations: ids,
                    class,
                } => {
                    for id in ids {
                        let at = table.declared_at(id, &compiled.rule, declarations)?;
                        table.declared[at].classes.push((index, *class));
                    }
                }
            }
        }
        table.attach(policies);
        Ok(table)
    }

    /// Whether no declaration rule reads anything.
    pub fn is_empty(&self) -> bool {
        self.declared.is_empty() && self.unresolved.is_none()
    }

    /// Gives each declaration that a listener rule reads the policies of its provider.
    fn attach(&mut self, policies: &[TlsPolicy]) {
        for one in self.declared.iter_mut().filter(|d| !d.classes.is_empty()) {
            one.policies = policies
                .iter()
                .filter(|policy| {
                    policy.provider == one.declaration.provider
                        && policy.set == one.declaration.policy_set
                })
                .cloned()
                .collect();
        }
    }

    fn add(
        &mut self,
        index: usize,
        rule: &Arc<Rule>,
        declarations: &[Declaration],
    ) -> Result<(), EngineError> {
        let Pattern::Declaration {
            select: DeclarationPattern::Values(mappings),
            ..
        } = &rule.pattern
        else {
            return Ok(());
        };
        for mapping in mappings {
            for id in &mapping.declarations {
                let at = self.declared_at(id, rule, declarations)?;
                for entry in &mapping.values {
                    let size = entry.size.as_ref().map(|size| whole(&size.pattern, rule));
                    self.declared[at].readings.push(Reading {
                        rule: index,
                        pattern: whole(&entry.pattern, rule)?,
                        entry: entry.clone(),
                        usage: mapping.usage.clone(),
                        size: size.transpose()?,
                    });
                }
            }
        }
        Ok(())
    }

    /// The position of the declaration `id`, added on first use.
    fn declared_at(
        &mut self,
        id: &str,
        rule: &Rule,
        declarations: &[Declaration],
    ) -> Result<usize, EngineError> {
        if let Some(at) = self.declared.iter().position(|d| d.declaration.id == id) {
            return Ok(at);
        }
        let declaration = declarations
            .iter()
            .find(|declaration| declaration.id == id)
            .ok_or_else(|| EngineError::new(&rule.id, "a declaration is missing"))?;
        let quiet = declaration
            .quiet
            .iter()
            .map(|expression| whole(expression, rule))
            .collect::<Result<_, _>>()?;
        self.declared.push(Declared {
            declaration: declaration.clone(),
            quiet,
            readings: Vec::new(),
            classes: Vec::new(),
            policies: Vec::new(),
        });
        Ok(self.declared.len() - 1)
    }
}

/// `expression` anchored to the whole value, letter case exact.
fn whole(expression: &str, rule: &Rule) -> Result<Regex, EngineError> {
    RegexBuilder::new(&format!(r"\A(?:{expression})\z"))
        .size_limit(SCANNER_REGEX_SIZE_LIMIT)
        .build()
        .map_err(|_| EngineError::new(&rule.id, "a value expression does not compile"))
}
