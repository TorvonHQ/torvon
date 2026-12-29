//! What both layouts derive from the targets.

mod gaps;
mod order;
mod rules;
mod words;

pub use gaps::{certificate_unread, gaps, is_partial, unmeasured};
pub use order::{is_measured, ordered, worst};
pub use rules::{rules, RuleSummary};
pub use words::{
    acceptance_words, answer_words, ca_key_words, is_unanswered, key_exchange_kind, key_words,
    mlkem_not_negotiated, MLKEM_NOT_NEGOTIATED,
};
