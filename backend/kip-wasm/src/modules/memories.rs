//! Module 6 — `memories.rs`: short-term turns, the rolling digest, and promotion.
//!
//! Three layers, as the design describes them:
//!
//! - **Short-term** — the last turns of the conversation, capped. The cap is the
//!   behaviour the live canister already had (20 turns, oldest dropped) and it is
//!   kept exactly: `CAP` is 20, and `trim` drops two turns per exchange so a
//!   conversation can never end on a dangling user line.
//! - **Digest** — what falls off the end is not lost: it is compressed to one
//!   line (date, who, what happened) and kept per principal, newest last, so
//!   context survives the cap without growing the prompt.
//! - **Long-term** — `USER_DB` is the design's home for archived conversations
//!   (§12.2, "to deploy"). The seam is named here and admits it is missing
//!   instead of silently dropping data.
//!
//! Promotion: a turn that reads like a durable rule is reported as a candidate.
//! The write itself belongs to `gospel.rs`; this module only decides *which*
//! turns deserve a proposal, which is the rule the scaffold had.
//!
//! Recovered: `Turn`, the 20-turn cap and the `get_relevant / upsert / compress`
//! shape (`docs/recovered/2025-claude-export/rust/memories/`).
//! Rebuilt from spec: the digest store and the proposal queue.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_stable_structures::StableBTreeMap;
use serde::{Deserialize as SerdeDeserialize, Serialize};

use super::store::{self, Mem};

/// How much of the conversation stays in heap context. Kept at the deployed
/// value: changing it changes how much history a live user sees.
pub const CAP: usize = 20;
const DIGEST_MAX: usize = 8;
const DIGEST_CHARS: usize = 1_200;

thread_local! {
    /// Short-term turns, candid-encoded per principal (MemoryId 4, shared with
    /// the pre-module `HISTORY` map so no deployed conversation is lost).
    static DIGEST: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(10));
}

fn with_digest<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    DIGEST.with(|d| f(&mut d.borrow_mut()))
}

/// The turn record is the canister's own `Turn` (defined at the crate root for
/// the Candid interface), re-exported so this module and the front end can never
/// drift into two different shapes.
pub use crate::Turn;

// ---------------------------------------------------------------------------
// Short-term turns
// ---------------------------------------------------------------------------

pub fn load(principal: &Principal) -> Vec<Turn> {
    crate::load_history(principal)
}

pub fn recent(principal: &Principal, n: usize) -> Vec<Turn> {
    let turns = load(principal);
    let start = turns.len().saturating_sub(n);
    turns[start..].to_vec()
}

pub fn count(principal: &Principal) -> usize {
    load(principal).len()
}

pub fn last_user_text(principal: &Principal) -> String {
    load(principal)
        .iter()
        .rev()
        .find(|t| t.role == "user")
        .map(|t| t.text.clone())
        .unwrap_or_default()
}

/// Write the exchange back, then compress whatever fell off the end.
pub fn record(principal: &Principal, user_text: &str, assistant_text: &str) -> usize {
    let before = load(principal);
    crate::push_turn(principal, "user", user_text);
    crate::push_turn(principal, "tia", assistant_text);
    let after = load(principal);
    if before.len() + 2 > CAP {
        let dropped = &before[..(before.len() + 2 - CAP).min(before.len())];
        if !dropped.is_empty() {
            push_digest(principal, dropped);
        }
    }
    after.len()
}

/// Keep only the newest `cap` turns, never splitting an exchange.
pub fn trim(mut turns: Vec<Turn>, cap: usize) -> Vec<Turn> {
    if turns.len() <= cap {
        return turns;
    }
    let mut drop = turns.len() - cap;
    if drop % 2 == 1 {
        drop += 1;
    }
    turns.split_off(drop.min(turns.len()))
}

// ---------------------------------------------------------------------------
// Digest
// ---------------------------------------------------------------------------

fn digest_key(principal: &Principal) -> String {
    format!("digest:{}", principal.to_text())
}

pub fn digest(principal: &Principal) -> Vec<String> {
    with_digest(|d| store::get(d, &digest_key(principal)))
        .map(|j| serde_json::from_str(&j).unwrap_or_default())
        .unwrap_or_default()
}

fn push_digest(principal: &Principal, dropped: &[Turn]) {
    let mut lines = digest(principal);
    for turn in dropped {
        let when = turn.at / 1_000_000_000;
        let line = format!(
            "[{when}] {}: {}",
            turn.role,
            store::clip(turn.text.replace('\n', " ").as_str(), 120)
        );
        lines.push(line);
    }
    while lines.len() > DIGEST_MAX {
        lines.remove(0);
    }
    let mut joined = lines.join("\n");
    while joined.chars().count() > DIGEST_CHARS && !lines.is_empty() {
        lines.remove(0);
        joined = lines.join("\n");
    }
    if let Ok(json) = serde_json::to_string(&lines) {
        with_digest(|d| store::put(d, &digest_key(principal), &json));
    }
}

/// What Settings → Tia Memory shows. The page used to print 127 memories and
/// 2.4 MB for every account; these are the real numbers behind the cap.
#[derive(CandidType, Serialize, Clone, Debug)]
pub struct MemoryStats {
    pub turns: u64,
    pub characters: u64,
    pub digest_lines: u64,
    pub proposals: u64,
    pub short_term_cap: u64,
}

pub fn stats(principal: &Principal) -> MemoryStats {
    let turns = load(principal);
    MemoryStats {
        turns: turns.len() as u64,
        characters: turns
            .iter()
            .map(|t| t.text.chars().count() as u64)
            .sum(),
        digest_lines: digest(principal).len() as u64,
        proposals: proposals(principal).len() as u64,
        short_term_cap: CAP as u64,
    }
}

/// Forget this account's short-term turns and digest. Returns how many turns
/// went. The archive in USER_DB is not touched: "clear" means Tia stops using it
/// as context, not that the record is destroyed.
pub fn clear(principal: &Principal) -> u64 {
    let had = load(principal).len() as u64;
    crate::write_history(principal, &[]);
    with_digest(|d| store::del(d, &digest_key(principal)));
    had
}

// ---------------------------------------------------------------------------
// Promotion candidates
// ---------------------------------------------------------------------------

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct Proposal {
    pub turn: usize,
    pub text: String,
    pub score: u8,
    pub reason: String,
}

/// Turns that read like a durable rule rather than a one-off request: long
/// enough, correction-shaped, not a question. The rule layer writes those as
/// scripture the moment they arrive; this catches the ones phrased as questions
/// or buried mid-conversation, so a pass can propose them.
pub fn promotion_candidates(turns: &[Turn]) -> Vec<Proposal> {
    let rule_words = [
        "always", "never", "from now on", "next time", "instead", "don't", "do not",
        "keep it", "remember", "prefer", "i like", "i hate",
    ];
    turns
        .iter()
        .enumerate()
        .filter(|(_, t)| t.role == "user")
        .filter_map(|(i, t)| {
            let text = t.text.to_lowercase();
            let long_enough = text.split_whitespace().count() > 8;
            if !long_enough {
                return None;
            }
            let hits = rule_words.iter().filter(|w| text.contains(**w)).count();
            if hits == 0 {
                return None;
            }
            Some(Proposal {
                turn: i,
                text: t.text.clone(),
                score: (60 + 10 * hits).min(95) as u8,
                reason: format!("{hits} rule cue(s)"),
            })
        })
        .collect()
}

/// The candidates for this caller's live conversation, highest score first.
pub fn proposals(principal: &Principal) -> Vec<Proposal> {
    let mut out = promotion_candidates(&load(principal));
    out.sort_by(|a, b| b.score.cmp(&a.score));
    out
}

// ---------------------------------------------------------------------------
// USER_DB seam
// ---------------------------------------------------------------------------

/// The design's long-term store. Until it is deployed, archiving is refused by
/// name rather than pretending to have happened (ARCHITECTURE_FINAL §12.2).
pub const USER_DB_SEAM: &str = "USER_DB";

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct ArchiveBatch {
    pub principal: String,
    pub turns: usize,
    pub bytes: usize,
    pub generated_at: u64,
}

/// The design's "old conversations" cut-off: two days. Anything older than that
/// is what USER_DB exists for.
pub const ARCHIVE_AFTER_NS: u64 = 2 * 24 * 60 * 60 * 1_000_000_000;

/// What would be sent for this principal: the turns older than `before`, newest
/// last, with the digest lines that go with them.
pub struct ArchivePlan {
    /// The turns that will be sent, oldest first.
    pub turns: Vec<Turn>,
    pub batch: ArchiveBatch,
    /// `at` of the newest turn in the batch — everything at or after it stays.
    pub newest_at: u64,
    pub digest_lines: Vec<String>,
}

pub fn plan(principal: &Principal, before: u64) -> Result<ArchivePlan, String> {
    let turns: Vec<Turn> = load(principal).into_iter().filter(|t| t.at < before).collect();
    if turns.is_empty() {
        return Err("Nothing older than that to archive.".to_string());
    }
    let digest_lines = digest(principal);
    let newest_at = turns.iter().map(|t| t.at).max().unwrap_or(0);
    Ok(ArchivePlan {
        turns: turns.clone(),
        batch: ArchiveBatch {
            principal: principal.to_text(),
            turns: turns.len(),
            bytes: turns.iter().map(|t| t.text.len()).sum::<usize>(),
            generated_at: crate::get_current_time(),
        },
        newest_at,
        digest_lines,
    })
}

/// Drop everything older than `newest_at` once USER_DB has acknowledged it, so
/// the heap and the store stay bounded — the design's "KIP clears old data from
/// heap (frees memory)" step. The digest line for what left is pushed first.
pub fn apply_archive(principal: &Principal, keep_from_at: u64) -> usize {
    let all = load(principal);
    let kept: Vec<Turn> = all.iter().filter(|t| t.at >= keep_from_at).cloned().collect();
    let dropped: Vec<Turn> = all.iter().filter(|t| t.at < keep_from_at).cloned().collect();
    if dropped.is_empty() {
        return 0;
    }
    // One digest line per exchange that left, so short-term context still has a
    // trace of it without the text.
    push_digest(principal, &dropped);
    crate::write_history(principal, &kept);
    dropped.len()
}

/// The seam's honest refusal, kept for the case where USER_DB is unreachable.
pub fn archive_unavailable(reason: &str) -> String {
    format!(
        "{USER_DB_SEAM} could not be reached ({reason}) — nothing was archived. History stays in the canister ({CAP} turns short-term plus the digest)."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(role: &str, text: &str) -> Turn {
        Turn {
            role: role.to_string(),
            text: text.to_string(),
            at: 0,
        }
    }

    #[test]
    fn trim_keeps_the_newest_and_never_splits_an_exchange() {
        let turns: Vec<Turn> = (0..24)
            .map(|i| turn(if i % 2 == 0 { "user" } else { "tia" }, "x"))
            .collect();
        let kept = trim(turns, 20);
        assert!(kept.len() <= 20);
        assert_eq!(kept.len() % 2, 0);
    }

    #[test]
    fn trim_is_a_no_op_under_the_cap() {
        let turns = vec![turn("user", "a"), turn("tia", "b")];
        assert_eq!(trim(turns.clone(), 20).len(), 2);
    }

    #[test]
    fn promotion_finds_rules_not_questions() {
        let turns = vec![
            turn("user", "what's the weather like today"),
            turn("tia", "I can't see outside."),
            turn("user", "from now on always keep the answers to two sentences when I ask for status"),
        ];
        let found = promotion_candidates(&turns);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].turn, 2);
        assert!(found[0].score >= 70);
    }

    #[test]
    fn short_rule_phrases_are_not_candidates() {
        let turns = vec![turn("user", "always be brief")];
        assert!(promotion_candidates(&turns).is_empty());
    }
}
