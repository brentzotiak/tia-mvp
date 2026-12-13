//! Module 6 — `memories.rs`: short-term conversation and promotion.
//!
//! Three layers, per the design: short-term turns (live, capped), per-user memory
//! (what a user's own anchors say about them), long-term (USER_DB, not deployed
//! yet). This module owns the first today and names the seam for the other two.
//!
//! Status: wired for short-term. `promotion_candidates` is the rule that decides
//! which turns look like a rule worth raising to scripture — today it only reports
//! them; the write itself stays with the caller (self-anchoring in the rule layer).

use super::manager::RequestContext;

/// Write the turn back and report how many turns the caller now has in context.
pub fn record(ctx: &RequestContext, user_text: &str, assistant_text: &str) -> usize {
    crate::push_turn(&ctx.caller, "user", user_text);
    crate::push_turn(&ctx.caller, "tia", assistant_text);
    crate::load_history(&ctx.caller).len()
}

/// Turns that read like a durable rule rather than a one-off request: long
/// enough, correction-shaped, not a question. The rule layer writes those as
/// scripture when they arrive; this catches the ones phrased as questions or
/// buried mid-conversation, so a nightly pass could propose them.
pub fn promotion_candidates(turns: &[crate::Turn]) -> Vec<usize> {
    turns
        .iter()
        .enumerate()
        .filter(|(_, t)| t.role == "user")
        .filter(|(_, t)| {
            let text = t.text.to_lowercase();
            let long_enough = text.split_whitespace().count() > 8;
            let rule_words = [
                "always", "never", "from now on", "next time", "instead", "don't", "do not",
                "keep it", "remember",
            ];
            long_enough && rule_words.iter().any(|w| text.contains(w))
        })
        .map(|(i, _)| i)
        .collect()
}

/// How much of the conversation stays in context before it is summarised. The
/// canister keeps 20 turns today (KIP stable memory); USER_DB lifts that.
pub const SHORT_TERM_TURNS: usize = 20;

pub fn context_is_full(turns: &[crate::Turn]) -> bool {
    turns.len() >= SHORT_TERM_TURNS
}
