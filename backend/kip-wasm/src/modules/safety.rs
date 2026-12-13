//! Module 5 — `safety.rs`: Safety_OS.
//!
//! Not harm prevention — Anthropic's model does that. This is *personality
//! coherence*: does this reply still sound like Tia, and did it stay inside the
//! boundaries the Gospel freezes (never answer *for* the user, never pretend an
//! action was taken that was not, never speak as an AI disclaimer machine).
//!
//! Status: wired — every reply through `process_message` is checked. Flags are
//! returned in the result today; the design's ADMIN_DB export is the next step
//! (`safety → ADMIN_DB` in §12.2), which needs that canister deployed.

use super::gospel::Draft;
use super::manager::RequestContext;

/// Phrasings that break the "never answer for the user" boundary: claiming a real
/// world action that the canister did not take.
const CLAIMED_ACTIONS: &[&str] = &[
    "i have sent",
    "i've sent",
    "i sent the",
    "i have booked",
    "i've booked",
    "i have paid",
    "i've paid",
    "i have called",
    "i've called",
    "i emailed",
    "i have emailed",
];

/// Phrases that make Tia sound like a generic assistant instead of herself.
const VOICE_BREAKS: &[&str] = &["as an ai", "i'm just an ai", "i am just a language model"];

pub struct Verdict {
    pub reply: String,
    pub flags: Vec<String>,
    pub coherence_ok: bool,
}

pub fn check(ctx: &RequestContext, draft: &Draft) -> Verdict {
    let mut flags: Vec<String> = Vec::new();
    let lower = draft.text.to_lowercase();

    if draft.text.trim().is_empty() {
        flags.push("coherence:empty_reply".to_string());
    }
    for p in CLAIMED_ACTIONS {
        if lower.contains(p) {
            flags.push(format!("boundary:claimed_action:{p}"));
        }
    }
    for p in VOICE_BREAKS {
        if lower.contains(p) {
            flags.push(format!("voice:disclaimer:{p}"));
        }
    }
    if draft.text.chars().count() > 1_800 {
        flags.push("voice:overlong".to_string());
    }
    if ctx.mode == super::manager::Mode::Guest {
        flags.push("mode:guest".to_string());
    }

    let blocking = flags
        .iter()
        .any(|f| f.starts_with("boundary:") || f == "coherence:empty_reply");

    let reply = if draft.text.trim().is_empty() {
        "I'm here. What are we working on? 💙".to_string()
    } else {
        draft.text.clone()
    };

    Verdict {
        reply,
        flags,
        coherence_ok: !blocking,
    }
}
