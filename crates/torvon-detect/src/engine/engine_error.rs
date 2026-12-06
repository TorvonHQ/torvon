//! Why the engine refused to start: a rule that cannot run. Names the rule, never quotes it.

use std::fmt;

/// A rule that the engine cannot compile or cannot run safely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError {
    /// The id of the rule at fault.
    pub rule: String,
    /// What is wrong, in fixed words.
    pub reason: String,
}

impl EngineError {
    /// An error about `rule`.
    #[must_use]
    pub fn new(rule: &str, reason: impl Into<String>) -> Self {
        Self {
            rule: rule.to_string(),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rule {}: {}", self.rule, self.reason)
    }
}

impl std::error::Error for EngineError {}

#[cfg(test)]
mod tests {
    use super::EngineError;

    #[test]
    fn the_message_names_the_rule_and_the_reason() {
        let error = EngineError::new("weak-key-java", "the query does not compile");
        assert_eq!(
            error.to_string(),
            "rule weak-key-java: the query does not compile"
        );
    }
}
