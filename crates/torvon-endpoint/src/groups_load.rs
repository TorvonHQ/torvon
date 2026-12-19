//! The key exchange groups the scan probes, read from data built into the binary (FR-007).

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::data_error::DataError;

const FILE: &str = "groups.toml";
const BUILTIN: &str = include_str!("../data/groups.toml");

/// What kind of key exchange a group is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GroupClass {
    /// ML-KEM combined with an elliptic curve.
    HybridMlkem,
    /// ML-KEM alone.
    PureMlkem,
    /// A group from a draft that a standard group replaced.
    Draft,
    /// An elliptic curve alone.
    Classical,
}

/// How a group is probed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProbeKind {
    /// By completing a handshake that offers only this group.
    Rustls,
    /// Listed, and always reported as not measured.
    Never,
}

/// One key exchange group.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// The registry name.
    pub name: String,
    /// The registry code point.
    pub wire_id: u16,
    /// What kind of key exchange it is.
    pub class: GroupClass,
    /// The release that probes it.
    pub phase: u8,
    /// How it is probed.
    pub probe: ProbeKind,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BrowserDefault {
    groups: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupFile {
    group: Vec<Group>,
    browser_default: BrowserDefault,
}

/// The groups in probe order and the offer of a current browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupTable {
    groups: Vec<Group>,
    browser_default: Vec<String>,
}

impl GroupTable {
    /// Every group, in probe order.
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The group with this name.
    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|group| group.name == name)
    }

    /// The groups a current browser offers, in its order of preference (FR-008).
    pub fn browser_default(&self) -> &[String] {
        &self.browser_default
    }
}

/// The table built into this binary.
pub fn builtin_groups() -> Result<GroupTable, DataError> {
    parse_groups(BUILTIN)
}

/// Reads a group table, refusing unknown keys, repeated groups and an offer naming no group.
pub fn parse_groups(text: &str) -> Result<GroupTable, DataError> {
    let fail = |problem| DataError {
        file: FILE,
        problem,
    };
    let file: GroupFile = toml::from_str(text).map_err(|_| fail("not a group table"))?;
    let table = GroupTable {
        groups: file.group,
        browser_default: file.browser_default.groups,
    };
    let names: BTreeSet<&str> = table.groups.iter().map(|g| g.name.as_str()).collect();
    let ids: BTreeSet<u16> = table.groups.iter().map(|g| g.wire_id).collect();
    if names.len() != table.groups.len() || ids.len() != table.groups.len() {
        return Err(fail("a group is listed twice"));
    }
    let offer = &table.browser_default;
    if offer.is_empty() || !offer.iter().all(|name| names.contains(name.as_str())) {
        return Err(fail("the browser default offer names no listed group"));
    }
    Ok(table)
}
