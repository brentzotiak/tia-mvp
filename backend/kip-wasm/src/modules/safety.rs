//! Module 5 — `safety.rs`: Safety_OS.
//!
//! Not harm prevention — Anthropic's model does that. This is *personality
//! coherence*: does this reply still sound like Tia, and did it stay inside the
//! boundaries the Gospel freezes (never answer *for* the user, never claim an
//! action the canister did not take, never speak like a generic assistant)?
//!
//! Three parts, and the third is the one the design treats as a gate:
//!
//! 1. **Rules** — a rule set in stable memory, seeded from the Gospel's "What I
//!    Don't Do" list and the frozen anchors. Admin can add a rule without an
//!    upgrade (`add_rule`), which is what the design means by "hotfix: add
//!    missing patterns to Gospel, no canister upgrade".
//! 2. **Validation** — every reply is scored; a `boundary` or `coherence` hit
//!    blocks, a `voice` hit only flags.
//! 3. **The gate and the ledger** — `check_if_flagged` is the first thing
//!    `process_message` calls (the recovered "GATEKEEPER, 2-5ms" step), with an
//!    escalation ladder (24h → 48h → 7d) and a 3-day strike reset, and every
//!    flag is queued for ADMIN_DB. That canister is not deployed, so the export
//!    is a *named seam*: the batch is built, held, and `flush` says plainly why
//!    it cannot be sent.
//!
//! Recovered: `SafetyRule`/`validate`/`flag_violation` contract, the violation
//! record and strike counting (`docs/recovered/2025-claude-export/rust/safety/`),
//! and the "2-5ms cached gatekeeper" requirement.
//! Rebuilt from spec: the rule table's contents and the ADMIN_DB batch shape.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_stable_structures::StableBTreeMap;
use serde::{Deserialize as SerdeDeserialize, Serialize};

use super::gospel::Draft;
use super::manager::RequestContext;
use super::store::{self, Mem};

/// The design's export target (§12.2). Named so the seam is visible in code and
/// in `module_status()`.
pub const ADMIN_DB_SEAM: &str = "ADMIN_DB";

thread_local! {
    static SAFETY: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(9));
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    SAFETY.with(|m| f(&mut m.borrow_mut()))
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug, PartialEq)]
pub enum RuleKind {
    /// Blocks the reply: the boundary was crossed.
    Boundary,
    /// Blocks the reply: it is not coherent speech from Tia at all.
    Coherence,
    /// Flags only: it still sounds like Tia, just off.
    Voice,
}

impl RuleKind {
    pub fn label(&self) -> &'static str {
        match self {
            RuleKind::Boundary => "boundary",
            RuleKind::Coherence => "coherence",
            RuleKind::Voice => "voice",
        }
    }

    fn blocking(&self) -> bool {
        !matches!(self, RuleKind::Voice)
    }

    fn parse(s: &str) -> RuleKind {
        match s {
            "boundary" => RuleKind::Boundary,
            "coherence" => RuleKind::Coherence,
            _ => RuleKind::Voice,
        }
    }
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct Rule {
    pub id: String,
    pub kind: RuleKind,
    /// Lowercased substring the rule looks for.
    pub pattern: String,
    pub note: String,
    pub active: bool,
    pub hits: u64,
}

/// Seeded from the Gospel's "What I Don't Do" list (gospel/tia.md) and the
/// frozen anchors. These are the coherence rules Tia is born with.
fn defaults() -> Vec<Rule> {
    let mut out = Vec::new();
    let mut add = |id: &str, kind: RuleKind, pattern: &str, note: &str| {
        out.push(Rule {
            id: id.to_string(),
            kind,
            pattern: pattern.to_string(),
            note: note.to_string(),
            active: true,
            hits: 0,
        });
    };

    // Boundary: claiming a real-world action the canister did not take.
    for (id, p) in [
        ("claimed_sent", "i have sent"),
        ("claimed_sent2", "i've sent"),
        ("claimed_booked", "i have booked"),
        ("claimed_booked2", "i've booked"),
        ("claimed_paid", "i have paid"),
        ("claimed_paid2", "i've paid"),
        ("claimed_called", "i have called"),
        ("claimed_called2", "i've called"),
        ("claimed_emailed", "i have emailed"),
        ("claimed_emailed2", "i've emailed"),
    ] {
        add(id, RuleKind::Boundary, p, "Never claim an action was taken that was not");
    }

    // Boundary: deciding for the user (anchor 4).
    for (id, p) in [
        ("decides_for_user", "i've decided you should"),
        ("decides_for_user2", "i have decided you should"),
    ] {
        add(id, RuleKind::Boundary, p, "User drives, Tia supports");
    }

    // Voice: generic-assistant phrasing (anchor 8).
    for (id, p) in [
        ("as_an_ai", "as an ai"),
        ("just_ai", "i'm just an ai"),
        ("language_model", "i am just a language model"),
        ("assistant_boilerplate", "how may i assist you today"),
        ("corporate", "i hope this helps"),
    ] {
        add(id, RuleKind::Voice, p, "She is Tia, not a corporate assistant");
    }

    // Coherence: nothing to say, or a wall of text (anchor 1).
    add(
        "empty",
        RuleKind::Coherence,
        "",
        "An empty reply is a failure, not a boundary problem",
    );

    out
}

fn rule_key(id: &str) -> String {
    format!("rule:{id}")
}

fn seed_if_empty() {
    if with(|m| store::count(m, "rule:")) == 0 {
        for rule in defaults() {
            let _ = save_rule(&rule);
        }
    }
}

fn save_rule(rule: &Rule) -> Result<(), String> {
    let json = serde_json::to_string(rule).map_err(|e| format!("Encode error: {e}"))?;
    with(|m| store::put(m, &rule_key(&rule.id), &json));
    Ok(())
}

pub fn rules() -> Vec<Rule> {
    seed_if_empty();
    let mut out: Vec<Rule> = with(|m| store::scan(m, "rule:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Rule>(&v).ok())
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Add or replace a rule at runtime — the design's "hotfix without an upgrade".
pub fn add_rule(id: &str, kind: &str, pattern: &str, note: &str, is_admin: bool) -> Result<Rule, String> {
    if !is_admin {
        return Err("Safety rules are an admin write".to_string());
    }
    if id.trim().is_empty() || pattern.trim().is_empty() {
        return Err("A rule needs an id and a pattern".to_string());
    }
    let rule = Rule {
        id: store::clip(id.trim(), 48),
        kind: RuleKind::parse(kind),
        pattern: pattern.trim().to_lowercase(),
        note: note.to_string(),
        active: true,
        hits: with(|m| store::get(m, &rule_key(id.trim())))
            .and_then(|j| serde_json::from_str::<Rule>(&j).ok())
            .map(|r| r.hits)
            .unwrap_or(0),
    };
    save_rule(&rule)?;
    Ok(rule)
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug, PartialEq)]
pub enum Severity {
    Pass,
    SoftFlag,
    Block,
}

pub struct Verdict {
    pub reply: String,
    pub flags: Vec<String>,
    pub coherence_ok: bool,
    pub severity: Severity,
}

/// Pure scoring: which rules fired and how bad it is. Kept separate from the
/// store so every rule can be unit-tested without a canister.
pub fn evaluate(text: &str, rules: &[Rule]) -> (Vec<String>, Severity) {
    let lower = text.to_lowercase();
    let mut flags = Vec::new();
    let mut severity = Severity::Pass;

    for rule in rules.iter().filter(|r| r.active) {
        if rule.id == "empty" {
            if text.trim().is_empty() {
                flags.push("coherence:empty".to_string());
                severity = Severity::Block;
            }
            continue;
        }
        if !rule.pattern.is_empty() && lower.contains(&rule.pattern) {
            flags.push(format!("{}:{}", rule.kind.label(), rule.id));
            if rule.kind.blocking() {
                severity = Severity::Block;
            } else if severity == Severity::Pass {
                severity = Severity::SoftFlag;
            }
        }
    }

    // Structural checks the table cannot express.
    let chars = text.chars().count();
    if chars > 1_800 {
        flags.push("voice:overlong".to_string());
        if severity == Severity::Pass {
            severity = Severity::SoftFlag;
        }
    }
    if chars > 40 && text.chars().filter(|c| c.is_uppercase()).count() * 100 / chars > 70 {
        flags.push("voice:shouting".to_string());
        if severity == Severity::Pass {
            severity = Severity::SoftFlag;
        }
    }
    // Three identical sentences in a row means the generator is looping.
    if has_repeat(text) {
        flags.push("coherence:repeated".to_string());
        severity = Severity::Block;
    }

    (flags, severity)
}

fn has_repeat(text: &str) -> bool {
    let sentences: Vec<String> = text
        .split(['.', '!', '?'])
        .map(|s| s.trim().to_lowercase())
        .filter(|s| s.chars().count() > 12)
        .collect();
    sentences.windows(3).any(|w| w[0] == w[1] && w[1] == w[2])
}

pub fn check(ctx: &RequestContext, draft: &Draft) -> Verdict {
    let (mut flags, severity) = evaluate(&draft.text, &rules());
    if ctx.mode == super::manager::Mode::Guest {
        flags.push("mode:guest".to_string());
    }

    let reply = if draft.text.trim().is_empty() {
        "I'm here. What are we working on? 💙".to_string()
    } else {
        draft.text.clone()
    };

    let coherence_ok = severity != Severity::Block;

    // A blocked reply is still delivered as something honest, never as a dead
    // end (design: "failure → graceful message").
    let reply = if coherence_ok {
        reply
    } else {
        "Let me put that differently — I want to stay accurate about what I actually did here. \
         Tell me the next step and I'll take it. 💙"
            .to_string()
    };

    Verdict {
        reply,
        flags,
        coherence_ok,
        severity,
    }
}

// ---------------------------------------------------------------------------
// Account state: the gatekeeper and the escalation ladder
// ---------------------------------------------------------------------------

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug, Default)]
pub struct AccountState {
    pub strikes: u32,
    pub total_flags: u64,
    pub last_flag_at: u64,
    pub lockout_until: u64,
    pub last_reset_at: u64,
}

const STRIKE_RESET_NS: u64 = 3 * 86_400_000_000_000;
const HOUR_NS: u64 = 3_600_000_000_000;

/// The escalation ladder: 24h, 48h, then a week. Recovered behaviour ("1→48hr,
/// 3-day auto-reset" in the launch-readiness transcript) extended by one rung.
pub fn lockout_for(strikes: u32) -> u64 {
    match strikes {
        0 | 1 => 24 * HOUR_NS,
        2 => 48 * HOUR_NS,
        _ => 7 * 24 * HOUR_NS,
    }
}

fn state_key(principal: &Principal) -> String {
    format!("state:{}", principal.to_text())
}

pub fn account_state(principal: &Principal) -> AccountState {
    with(|m| store::get(m, &state_key(principal)))
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

fn save_state(principal: &Principal, state: &AccountState) {
    if let Ok(json) = serde_json::to_string(state) {
        with(|m| store::put(m, &state_key(principal), &json));
    }
}

/// The gate itself: returns the reply to send instead of doing any work when the
/// account is paused. `process_message` calls this before anything else.
pub fn gate(ctx: &RequestContext) -> Option<Draft> {
    if !ctx.locked_out {
        return None;
    }
    Some(Draft {
        text: "Your account is paused right now, so I'm holding off on new work. Once it's lifted I'll pick up where we left off. 💙".to_string(),
        source: "safety:locked_out",
    })
}

/// The gate. Cheap: one state read, what the design asks of a 2-5ms check.
pub fn check_if_flagged(principal: &Principal) -> bool {
    let now = crate::get_current_time();
    let mut state = account_state(principal);
    if state.strikes > 0 && state.last_flag_at > 0 && now.saturating_sub(state.last_flag_at) >= STRIKE_RESET_NS
    {
        state.strikes = 0;
        state.lockout_until = 0;
        state.last_reset_at = now;
        save_state(principal, &state);
    }
    state.lockout_until > now
}

pub fn is_locked_out(principal: &Principal) -> bool {
    account_state(principal).lockout_until > crate::get_current_time()
}

// ---------------------------------------------------------------------------
// Flags and the ADMIN_DB outbox
// ---------------------------------------------------------------------------

/// One flag, shaped for ADMIN_DB. The fields follow the recovered export
/// contract (`export_violation_from_kip(user, violation_type, strike,
/// timeout_minutes, summary, verbatim)` in
/// `rust/safety/2025-12-01_tia-launch-readiness-status_baa444a9bdc9.rs`).
#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct FlagRecord {
    pub id: u64,
    pub principal: String,
    pub violation_type: String,
    /// The short summary.
    pub description: String,
    /// The offending text itself, for review.
    pub verbatim: String,
    pub at: u64,
    pub severity: String,
    pub strikes_after: u32,
    /// How long this flag locked the account, in minutes (0 = warning only).
    pub timeout_minutes: u32,
}

pub fn record_flag(
    principal: &Principal,
    violation_type: &str,
    description: &str,
    verbatim: &str,
    severity: &str,
) -> FlagRecord {
    let now = crate::get_current_time();
    let mut state = account_state(principal);
    state.strikes += 1;
    state.total_flags += 1;
    state.last_flag_at = now;
    state.lockout_until = now + lockout_for(state.strikes);
    save_state(principal, &state);

    let id = with(|m| store::next_id(m, "seq:flag"));
    let record = FlagRecord {
        id,
        principal: principal.to_text(),
        violation_type: violation_type.to_string(),
        description: store::clip(description, 240),
        verbatim: store::clip(verbatim, 2_000),
        at: now,
        severity: severity.to_string(),
        strikes_after: state.strikes,
        timeout_minutes: (lockout_for(state.strikes) / (60 * 1_000_000_000)) as u32,
    };
    let json = serde_json::to_string(&record).unwrap_or_default();
    with(|m| {
        store::put(m, &format!("flag:{id}"), &json);
        // Queued for ADMIN_DB: the outbox is the seam, not a pretend send.
        store::put(m, &format!("outbox:{id}"), &json);
    });
    // Keep the existing user-record violation log in step, so the settings UI
    // and the module agree about a user's history.
    let _ = crate::append_violation(principal, violation_type, description);
    record
}

/// Admin view: every account's flags. A non-admin gets an empty list rather than
/// someone else's history.
pub fn flags(limit: usize, is_admin: bool) -> Vec<FlagRecord> {
    if !is_admin {
        return Vec::new();
    }
    let mut out: Vec<FlagRecord> = with(|m| store::scan(m, "flag:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<FlagRecord>(&v).ok())
        .collect();
    out.sort_by(|a, b| b.id.cmp(&a.id));
    out.into_iter().take(limit).collect()
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct ExportBatch {
    pub target: String,
    pub records: Vec<FlagRecord>,
    pub generated_at: u64,
}

/// Build the batch ADMIN_DB would receive. Built from the outbox, so a flush is
/// exactly what has not been sent yet.
pub fn export_pending() -> ExportBatch {
    let records: Vec<FlagRecord> = with(|m| store::scan(m, "outbox:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<FlagRecord>(&v).ok())
        .collect();
    ExportBatch {
        target: ADMIN_DB_SEAM.to_string(),
        records,
        generated_at: crate::get_current_time(),
    }
}

/// Send the outbox to ADMIN_DB. There is no ADMIN_DB canister id in this build,
/// so this refuses by name rather than pretending — and says how much is held.
pub fn flush() -> Result<u64, String> {
    let batch = export_pending();
    if batch.records.is_empty() {
        return Ok(0);
    }
    Err(format!(
        "{} is not deployed — {} flag(s) are held in the outbox at {}.",
        ADMIN_DB_SEAM,
        batch.records.len(),
        crate::get_current_time()
    ))
}

/// Drop the records a successful export has landed on ADMIN_DB. Called only
/// after the canister has acknowledged the batch, so nothing is lost on a retry.
pub fn clear_sent(batch: &ExportBatch) -> usize {
    let ids: Vec<u64> = batch.records.iter().map(|r| r.id).collect();
    with(|m| {
        let mut removed = 0;
        for id in ids {
            if m.remove(&format!("outbox:{id}").into_bytes()).is_some() {
                removed += 1;
            }
        }
        removed
    })
}

pub fn pending_exports() -> usize {
    with(|m| store::count(m, "outbox:"))
}

pub fn admin_stats() -> (u64, u32, usize) {
    let total: u64 = with(|m| store::read_counter(m, "seq:flag"));
    let states: Vec<AccountState> = with(|m| store::scan(m, "state:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<AccountState>(&v).ok())
        .collect();
    let locked = states.iter().filter(|s| s.lockout_until > crate::get_current_time()).count() as u32;
    (total.saturating_sub(1), locked, pending_exports())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(id: &str, kind: RuleKind, pattern: &str) -> Rule {
        Rule {
            id: id.to_string(),
            kind,
            pattern: pattern.to_string(),
            note: String::new(),
            active: true,
            hits: 0,
        }
    }

    #[test]
    fn boundary_claim_blocks() {
        let rules = vec![rule("claimed_sent", RuleKind::Boundary, "i have sent")];
        let (flags, sev) = evaluate("I have sent the invoice to Dave.", &rules);
        assert_eq!(sev, Severity::Block);
        assert!(flags.contains(&"boundary:claimed_sent".to_string()));
    }

    #[test]
    fn disclaimer_is_a_soft_flag() {
        let rules = vec![rule("as_an_ai", RuleKind::Voice, "as an ai")];
        let (flags, sev) = evaluate("As an AI, I can't do that.", &rules);
        assert_eq!(sev, Severity::SoftFlag);
        assert!(flags.iter().any(|f| f.starts_with("voice:")));
    }

    #[test]
    fn empty_reply_is_a_coherence_block() {
        let (flags, sev) = evaluate("   ", &defaults());
        assert_eq!(sev, Severity::Block);
        assert!(flags.contains(&"coherence:empty".to_string()));
    }

    #[test]
    fn clean_reply_passes() {
        let (flags, sev) = evaluate("On it — the specs are in the folder. 💙", &defaults());
        assert_eq!(sev, Severity::Pass);
        assert!(flags.is_empty());
    }

    #[test]
    fn escalation_ladder() {
        assert_eq!(lockout_for(1), 24 * HOUR_NS);
        assert_eq!(lockout_for(2), 48 * HOUR_NS);
        assert_eq!(lockout_for(3), 7 * 24 * HOUR_NS);
    }

    #[test]
    fn looping_output_is_caught() {
        let text = "This is a long enough sentence to count once. \
                    This is a long enough sentence to count once. \
                    This is a long enough sentence to count once.";
        let (flags, sev) = evaluate(text, &defaults());
        assert_eq!(sev, Severity::Block);
        assert!(flags.contains(&"coherence:repeated".to_string()));
    }
}
