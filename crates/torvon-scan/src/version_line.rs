//! The text printed by `--version`.

/// Version of this tool, as printed after the command name by `--version`:
/// `<semver> (<source revision>) cyclonedx-<spec version> rules-<count>`.
pub fn version_text(rule_count: usize) -> String {
    format_version(
        env!("CARGO_PKG_VERSION"),
        env!("TORVON_GIT_SHA"),
        torvon_cbom::CYCLONEDX_SPEC_VERSION,
        rule_count,
    )
}

/// The tool line of the reports: the command name, then [`version_text`]. The report formats
/// read the version as the second word, so the name stays first.
pub fn tool_line(rule_count: usize) -> String {
    format!("torvon {}", version_text(rule_count))
}

fn format_version(semver: &str, revision: &str, cyclonedx: &str, rule_count: usize) -> String {
    format!("{semver} ({revision}) cyclonedx-{cyclonedx} rules-{rule_count}")
}

#[cfg(test)]
mod tests {
    use super::{format_version, tool_line};

    #[test]
    fn the_tool_line_starts_with_the_name_then_the_semver() {
        let line = tool_line(3);
        let mut words = line.split_whitespace();
        assert_eq!(words.next(), Some("torvon"));
        assert_eq!(words.next(), Some(env!("CARGO_PKG_VERSION")));
        assert!(line.ends_with(" rules-3"), "{line}");
    }

    #[test]
    fn the_rule_count_follows_rules_dash() {
        let text = format_version("0.1.0", "abc1234", "1.6", 12);
        assert!(text.ends_with(" rules-12"), "{text}");
    }

    #[test]
    fn version_text_has_the_documented_shape() {
        assert_eq!(
            format_version("0.1.0", "abc1234", "1.6", 0),
            "0.1.0 (abc1234) cyclonedx-1.6 rules-0"
        );
    }
}
