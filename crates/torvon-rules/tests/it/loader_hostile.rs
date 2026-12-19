//! Random, truncated and mutated input is refused or loaded, never a panic, in bounded time.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use std::time::{Duration, Instant};

use toml_samples::{file_of, valid_rule, EXTENDED_RULE, SECRET_RULE};
use torvon_rules::load_rules;

const INPUTS_MIN: usize = 10_000;
const TOTAL_BUDGET: Duration = Duration::from_secs(60);
const ONE_INPUT_BUDGET: Duration = Duration::from_secs(2);

/// A small linear congruential generator: the same sequence on every run and platform.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, limit: usize) -> usize {
        usize::try_from(self.next()).unwrap_or(0) % limit.max(1)
    }
}

fn valid_text() -> Vec<u8> {
    file_of(&[
        valid_rule("first-rule"),
        valid_rule("second-rule"),
        EXTENDED_RULE.to_string(),
        SECRET_RULE.to_string(),
    ])
    .into_bytes()
}

fn inputs() -> Vec<Vec<u8>> {
    let mut sequence = Sequence(0x7072_6f76_6564);
    let valid = valid_text();
    let mut all: Vec<Vec<u8>> = Vec::new();
    for length in 0..=valid.len() {
        all.push(valid[..length].to_vec());
    }
    for _ in 0..6_000 {
        let mut copy = valid.clone();
        for _ in 0..=sequence.below(8) {
            let at = sequence.below(copy.len());
            copy[at] = u8::try_from(sequence.below(256)).unwrap_or(0);
        }
        all.push(copy);
    }
    for _ in 0..5_000 {
        let length = sequence.below(2_048);
        let bytes = (0..length)
            .map(|_| u8::try_from(sequence.below(256)).unwrap_or(0))
            .collect();
        all.push(bytes);
    }
    all.push("[".repeat(100_000).into_bytes());
    all.push(format!("a = {}", "[".repeat(100_000)).into_bytes());
    all.push(format!("schema = 1\n[[rule]]\nid = \"{}\"\n", "x".repeat(900_000)).into_bytes());
    all.push(format!("schema = 1\n{}", "[[rule]]\n".repeat(50_000)).into_bytes());
    all
}

#[test]
fn every_hostile_input_gives_an_error_or_a_valid_set_in_bounded_time() {
    let all = inputs();
    assert!(all.len() >= INPUTS_MIN, "only {} inputs", all.len());
    let start = Instant::now();
    for input in &all {
        let one = Instant::now();
        let _ = load_rules(&[("hostile.toml", input.as_slice())]);
        assert!(
            one.elapsed() < ONE_INPUT_BUDGET,
            "one input took {:?}",
            one.elapsed()
        );
    }
    assert!(
        start.elapsed() < TOTAL_BUDGET,
        "run took {:?}",
        start.elapsed()
    );
}

#[test]
fn the_untouched_valid_text_still_loads() {
    let valid = valid_text();
    let set = load_rules(&[("valid.toml", valid.as_slice())]).expect("valid");
    assert_eq!(torvon_rules::RuleSet::len(&set), 4);
}
