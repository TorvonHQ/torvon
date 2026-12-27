//! The rules built into the binary: rule files embedded at build time.

use crate::name_catalogue::load_names;
use crate::rule_loader::load_rules;
use crate::rule_problem::RuleProblem;
use crate::rule_set::LoadedRuleSet;

/// Embedded rule files as `(name, text)`, one per language.
///
/// To add a file: create it in `rules/`, then add a line such as
/// `("java.toml", include_str!("../rules/java.toml")),`. A missing file fails the build.
const FILES: &[(&str, &str)] = &[
    ("java.toml", include_str!("../rules/java.toml")),
    ("ts.toml", include_str!("../rules/ts.toml")),
    ("js.toml", include_str!("../rules/js.toml")),
    ("csharp.toml", include_str!("../rules/csharp.toml")),
    ("terraform.toml", include_str!("../rules/terraform.toml")),
    (
        "terraform-aws.toml",
        include_str!("../rules/terraform-aws.toml"),
    ),
    (
        "terraform-tls-policies-aws.toml",
        include_str!("../rules/terraform-tls-policies-aws.toml"),
    ),
    (
        "terraform-tls.toml",
        include_str!("../rules/terraform-tls.toml"),
    ),
    (
        "libraries-java.toml",
        include_str!("../rules/libraries-java.toml"),
    ),
    (
        "libraries-dotnet.toml",
        include_str!("../rules/libraries-dotnet.toml"),
    ),
    (
        "libraries-npm.toml",
        include_str!("../rules/libraries-npm.toml"),
    ),
    (
        "csharp-config.toml",
        include_str!("../rules/csharp-config.toml"),
    ),
];

/// Loads the built-in catalogue. A failure is a defect in this build, not in user input.
pub fn builtin_rules() -> Result<LoadedRuleSet, Vec<RuleProblem>> {
    let sources: Vec<(&str, &[u8])> = FILES
        .iter()
        .map(|(name, text)| (*name, text.as_bytes()))
        .collect();
    let names = load_names(include_bytes!("../rules/algorithm-names.toml"))?;
    Ok(load_rules(&sources)?.with_names(names))
}

#[cfg(test)]
mod tests {
    use super::builtin_rules;
    use crate::rule_set::RuleSet;

    #[test]
    fn the_embedded_catalogue_loads() {
        let set = builtin_rules().expect("the built-in rules are valid");
        assert_eq!(set.len(), set.rules().len());
    }
}
