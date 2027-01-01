//! Module 4 — `gospel.rs`: Tia's voice, the frozen rules, and scripture.
//!
//! Three jobs, all of them the same job from different angles:
//!
//! 1. **Voice** — the words. Every greeting, acknowledgement and fallback comes
//!    from the phrase tables here (drawn from `docs/NL_PATTERN_LIBRARY.md`, which
//!    is the recovered natural-language library), varied by `pick` so she never
//!    sounds canned.
//! 2. **Frozen rules** — the fourteen Gospel anchors are compiled in and
//!    immutable. Promoting a scripture anchor freezes that anchor in place. It
//!    does not rewrite Zo or Gospel of Tia, and she cannot edit it afterwards.
//! 3. **Scripture** — the anchor store and every write path to it. This is the
//!    move the build brief asked for: scripture writes surface *here* instead of
//!    at the crate root. `add_anchor`, `update_anchor`, `delete_anchor`,
//!    `promote_anchor` and the mid-conversation auto-anchor all run through this
//!    module now.
//!
//! Recovered and kept close to the original: the `Anchor` record (all twelve
//! fields), the tier vocabulary (NR1/NR2/PROFESSIONAL), the "anchor starts as
//! scripture, promotion freezes it" rule, and the Gospel section splitter —
//! `docs/recovered/2025-claude-export/rust/gospel/` and the launch-readiness
//! transcript's `load() / apply_personality() / match_pattern()` contract.
//! Rebuilt from spec: the phrase tables' *selection* logic (the recovered
//! library is plain text), and the version-migration path.

use std::cell::RefCell;

use candid::{CandidType, Decode, Encode, Principal};
use ic_stable_structures::StableBTreeMap;
use serde::{Deserialize as SerdeDeserialize, Serialize};

use super::intelligence::ContextBundle;
use super::manager::{Mode, RequestContext};
use super::orchestrator::{Intent, Route, Strategy};
use super::store::{self, Mem};

// ---------------------------------------------------------------------------
// Frozen sources, compiled into the wasm.
// ---------------------------------------------------------------------------

const GOSPEL_TIA: &str = include_str!("../../gospel/tia.md");
const GOSPEL_ZO: &str = include_str!("../../gospel/zo.md");
const GOSPEL_TIA_V41: &str = include_str!("../../gospel/tia_v41.md");

/// The Gospel version this build speaks. A version is bumped (to the upgrade's
/// timestamp) whenever the frozen text changes, so any reply can be traced back
/// to the exact voice that produced it.
pub const VERSION: &str = "6.0";

thread_local! {
    static ANCHORS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> =
        RefCell::new(store::open(3));
}

fn with_anchors<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    ANCHORS.with(|a| f(&mut a.borrow_mut()))
}

// ---------------------------------------------------------------------------
// The anchor record (recovered unchanged in shape from the original scripture
// system: pattern -> correction -> result -> the instance it came from).
// ---------------------------------------------------------------------------

#[derive(CandidType, Serialize, SerdeDeserialize, Clone, Debug)]
pub struct Anchor {
    pub id: u64,
    pub tier: String,
    pub title: String,
    pub pattern: String,
    pub correction: String,
    pub result: String,
    pub example: String,
    /// "scripture" | "gospel"
    pub status: String,
    pub author: Principal,
    pub created_at: u64,
    pub promoted_at: Option<u64>,
    pub validated_by: Option<Principal>,
}

#[derive(CandidType, SerdeDeserialize, Clone, Debug)]
pub struct AnchorFields {
    pub tier: String,
    pub title: String,
    pub pattern: String,
    pub correction: String,
    pub result: String,
    pub example: String,
}

fn anchor_key(id: u64) -> Vec<u8> {
    id.to_be_bytes().to_vec()
}

pub fn save_anchor(anchor: &Anchor) -> Result<(), String> {
    let encoded = Encode!(anchor).map_err(|e| format!("Encoding error: {e}"))?;
    with_anchors(|a| {
        a.insert(anchor_key(anchor.id), encoded);
    });
    Ok(())
}

pub fn load_anchor(id: u64) -> Option<Anchor> {
    with_anchors(|a| {
        a.get(&anchor_key(id))
            .and_then(|encoded| Decode!(&encoded, Anchor).ok())
    })
}

pub fn all_anchors() -> Vec<Anchor> {
    let mut anchors: Vec<Anchor> = with_anchors(|a| {
        a.iter()
            .filter_map(|(_k, v)| Decode!(&v, Anchor).ok())
            .collect()
    });
    anchors.sort_by_key(|a| a.id);
    anchors
}

fn next_anchor_id() -> u64 {
    let next = crate::state_get("next_anchor_id")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1);
    crate::state_put("next_anchor_id", &(next + 1).to_string());
    next
}

pub fn format_anchor(anchor: &Anchor) -> String {
    format!(
        "**{tier} #{id}: {title}**\n\nPattern: {pattern}\n\nCorrection: {correction}\n\nResult: {result}\n\nReal-World Example: {example}\n",
        tier = anchor.tier,
        id = anchor.id,
        title = anchor.title,
        pattern = anchor.pattern,
        correction = anchor.correction,
        result = anchor.result,
        example = anchor.example
    )
}

pub fn scripture_text() -> String {
    let anchors = all_anchors();
    if anchors.is_empty() {
        return "SCRIPTURE — nothing written yet.".to_string();
    }
    let mut out = String::from("SCRIPTURE — my anchors, newest last\n\n");
    for a in anchors {
        out.push_str(&format_anchor(&a));
        out.push_str(&format!("\nStatus: {}\n\n", a.status));
    }
    out
}

/// Concatenated scripture, the form the context bundle wants.
pub fn scripture_for_context() -> String {
    let mut anchors: Vec<Anchor> = all_anchors()
        .into_iter()
        .filter(|a| a.status == "scripture" || a.status == "gospel")
        .collect();
    anchors.sort_by_key(|a| a.id);
    anchors.iter().map(format_anchor).collect::<Vec<_>>().join("\n---\n\n")
}

/// The document Brent can paste in chat. The id is hers to assign; the tier and
/// the four fields are his. Anything that does not match is not an anchor.
pub fn parse_anchor(text: &str) -> Option<AnchorFields> {
    let header = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())?
        .trim_matches('*')
        .trim();
    let (tier_part, title) = header.split_once(':')?;
    let tier = tier_part.split_whitespace().next()?.to_uppercase();
    if !matches!(tier.as_str(), "NR1" | "NR2" | "PROFESSIONAL" | "PROF") {
        return None;
    }
    let title = title.trim().trim_matches('*').trim();
    if title.is_empty() {
        return None;
    }
    let pattern = anchor_field(text, &["pattern:"])?;
    let correction = anchor_field(text, &["correction:"])?;
    let result = anchor_field(text, &["result:"])?;
    let example = anchor_field(text, &["real-world example:", "example:"])?;
    if pattern.chars().count() < 8 || correction.chars().count() < 8 {
        return None;
    }
    Some(AnchorFields {
        tier,
        title: title.to_string(),
        pattern,
        correction,
        result,
        example,
    })
}

fn anchor_field(text: &str, labels: &[&str]) -> Option<String> {
    let stops = [
        "pattern:",
        "correction:",
        "result:",
        "real-world example:",
        "example:",
        "status:",
    ];
    let mut capturing = false;
    let mut buf = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_lowercase();
        if let Some(label) = labels.iter().copied().find(|label| lower.starts_with(label)) {
            capturing = true;
            buf = trimmed[label.len()..].trim().to_string();
            continue;
        }
        if !capturing {
            continue;
        }
        if stops.iter().any(|stop| lower.starts_with(stop)) {
            break;
        }
        if !buf.is_empty() {
            buf.push(' ');
        }
        buf.push_str(trimmed);
    }
    let value = buf.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub fn add_anchor(fields: AnchorFields) -> Result<u64, String> {
    if !crate::is_admin_caller() {
        return Err("Scripture is an admin learning. Both gospels stay frozen.".to_string());
    }
    let caller = crate::require_known_or_admin()?;
    if fields.title.trim().is_empty() || fields.pattern.trim().is_empty() {
        return Err("An anchor needs a title and a pattern".to_string());
    }
    let id = next_anchor_id();
    let anchor = Anchor {
        id,
        tier: normalise_tier(&fields.tier),
        title: fields.title.trim().to_string(),
        pattern: fields.pattern,
        correction: fields.correction,
        result: fields.result,
        example: fields.example,
        status: "scripture".to_string(),
        author: caller,
        created_at: crate::get_current_time(),
        promoted_at: None,
        validated_by: None,
    };
    save_anchor(&anchor)?;
    Ok(id)
}

fn normalise_tier(tier: &str) -> String {
    match tier.trim().to_uppercase().as_str() {
        "NR1" => "NR1".to_string(),
        "PROFESSIONAL" | "PROF" => "PROFESSIONAL".to_string(),
        _ => "NR2".to_string(),
    }
}

pub fn update_anchor(id: u64, fields: AnchorFields) -> Result<Anchor, String> {
    let caller = ic_cdk::caller();
    let mut anchor = load_anchor(id).ok_or_else(|| "Anchor not found".to_string())?;
    if anchor.status == "gospel" {
        return Err("Anchor is already Gospel; Gospel is frozen".to_string());
    }
    if anchor.author != caller && !crate::is_admin_caller() {
        return Err("Only the author or admin can edit an anchor".to_string());
    }
    anchor.tier = normalise_tier(&fields.tier);
    anchor.title = fields.title;
    anchor.pattern = fields.pattern;
    anchor.correction = fields.correction;
    anchor.result = fields.result;
    anchor.example = fields.example;
    save_anchor(&anchor)?;
    Ok(anchor)
}

pub fn delete_anchor(id: u64) -> Result<(), String> {
    let caller = ic_cdk::caller();
    let anchor = load_anchor(id).ok_or_else(|| "Anchor not found".to_string())?;
    if anchor.status == "gospel" {
        return Err("Gospel anchors are frozen".to_string());
    }
    if anchor.author != caller && !crate::is_admin_caller() {
        return Err("Only the author or admin can delete an anchor".to_string());
    }
    with_anchors(|a| a.remove(&anchor_key(id)));
    Ok(())
}

/// Mark a scripture anchor for the next Gospel of Tia rollout. Admin only.
/// Neither gospel is written: Gospel of Tia is updated by hand in a rollout,
/// and Zo's Gospel is the frozen behavioral foundation.
pub fn promote(id: u64, is_admin: bool) -> Result<Anchor, String> {
    if !is_admin {
        return Err(format!(
            "Anchor #{id} stays scripture. Only you can mark one for a Gospel of Tia rollout."
        ));
    }
    mark_for_rollout(id, ic_cdk::caller())
}

fn mark_for_rollout(id: u64, validator: Principal) -> Result<Anchor, String> {
    let mut anchor = load_anchor(id).ok_or_else(|| format!("I don't have an anchor #{id}."))?;
    if anchor.status == "gospel" {
        return Err(format!(
            "#{id} is already in a frozen gospel. Those files change only on a rollout."
        ));
    }
    // Freeze the anchor itself. Zo and Gospel of Tia are files and are not
    // rewritten here — she cannot edit a frozen anchor, and she still answers
    // from it. That is the whole point of the gate: learning stays, identity
    // does not drift, and nothing permanent happens by accident.
    anchor.status = "gospel".to_string();
    anchor.promoted_at = Some(crate::now());
    anchor.validated_by = Some(validator);
    save_anchor(&anchor)?;
    Ok(anchor)
}

/// Mid-conversation correction becomes scripture. Duplicates are not written
/// twice: saying the same correction again returns the anchor that already holds
/// it, which is what stops the scripture file filling with repeats.
pub fn write_scripture(author: &Principal, pattern: &str, correction: &str) -> Option<(u64, bool)> {
    let needle = correction.trim().to_lowercase();
    if let Some(existing) = all_anchors()
        .into_iter()
        .find(|a| a.correction.trim().to_lowercase() == needle)
    {
        return Some((existing.id, true));
    }
    let id = next_anchor_id();
    let anchor = Anchor {
        id,
        tier: "NR2".to_string(),
        title: title_from(correction),
        pattern: pattern.to_string(),
        correction: correction.to_string(),
        result: String::new(),
        example: pattern.to_string(),
        status: "scripture".to_string(),
        author: *author,
        created_at: crate::now(),
        promoted_at: None,
        validated_by: None,
    };
    save_anchor(&anchor).ok().map(|_| (id, false))
}

pub fn title_from(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut title = words.iter().take(7).cloned().collect::<Vec<_>>().join(" ");
    if words.len() > 7 {
        title.push('…');
    }
    title
}

fn scripture_refused() -> Draft {
    Draft {
        text: "Scripture is a new learning for the admin only. Both gospels stay frozen — Zo is the foundation I already run on, and Gospel of Tia changes when you roll an update. 💙".to_string(),
        source: "gospel:scripture_refused",
    }
}

/// A pasted anchor becomes scripture. Only the admin writes it.
pub fn write_anchor(author: &Principal, is_admin: bool, fields: AnchorFields) -> Draft {
    if !is_admin || *author == Principal::anonymous() {
        return scripture_refused();
    }
    if fields.title.trim().is_empty() || fields.pattern.trim().is_empty() {
        return Draft {
            text: "An anchor needs a title and a pattern. 💙".to_string(),
            source: "gospel:scripture_failed",
        };
    }
    let id = next_anchor_id();
    let title = fields.title.trim().to_string();
    let anchor = Anchor {
        id,
        tier: normalise_tier(&fields.tier),
        title: title.clone(),
        pattern: fields.pattern,
        correction: fields.correction,
        result: fields.result,
        example: fields.example,
        status: "scripture".to_string(),
        author: *author,
        created_at: crate::now(),
        promoted_at: None,
        validated_by: None,
    };
    match save_anchor(&anchor) {
        Ok(()) => Draft {
            text: format!(
                "#{id} is scripture — \"{title}\". I'll use it from here. Both gospels stay frozen. When you want it in Gospel of Tia, say \"promote #{id}\" and I'll hand you the block for the next rollout. 💙"
            ),
            source: "gospel:anchor_written",
        },
        Err(_) => Draft {
            text: "I tried to write that anchor and it didn't take — paste it once more. 💙".to_string(),
            source: "gospel:scripture_failed",
        },
    }
}

/// Auto-anchor a correction in the flow of conversation and say so.
pub fn auto_anchor(author: &Principal, is_admin: bool, user_text: &str, correction: &str) -> Draft {
    if !is_admin || *author == Principal::anonymous() {
        return scripture_refused();
    }
    match write_scripture(author, user_text, correction) {
        Some((id, true)) => Draft {
            text: format!(
                "#{id} is already in scripture with that rule — I haven't written a second copy. \"promote #{id}\" when it's proven. 💙"
            ),
            source: "gospel:scripture_duplicate",
        },
        Some((id, false)) => Draft {
            text: pick(&[
                "Anchored as scripture #{id} — \"{title}\".\n\nLive now, and I'll use it. \"promote #{id}\" freezes this anchor in place: it stays, I still answer from it, and I can't edit it. I don't rewrite Zo or Gospel of Tia. 💙",
                "Written down: scripture #{id}, \"{title}\". I use it from here. Promote it when it has proved out and it freezes — the anchor stays, the gospel files don't change. 💙",
                "#{id} is in scripture — \"{title}\". Say \"promote #{id}\" when you want it frozen. I keep answering from it either way. 💙",
            ])
            .replace("{id}", &id.to_string())
            .replace("{title}", &title_from(correction)),
            source: "gospel:scripture_written",
        },
        None => Draft {
            text: "I tried to write that one down and it didn't take — say it again and I'll retry.".to_string(),
            source: "gospel:scripture_failed",
        },
    }
}

/// The question she missed, and the reply that missed it. The current message
/// is not stored yet, so the last exchange on the thread is the mistake.
fn prior_mistake(caller: &Principal) -> (String, String) {
    let turns = super::memories::recent(caller, 12);
    let mut mistake = String::new();
    let mut pattern = String::new();
    for turn in turns.iter().rev() {
        if mistake.is_empty() && turn.role != "user" {
            mistake = turn.text.clone();
            continue;
        }
        if !mistake.is_empty() && turn.role == "user" {
            pattern = turn.text.clone();
            break;
        }
    }
    if pattern.is_empty() {
        pattern = super::memories::last_user_text(caller);
    }
    (pattern, mistake)
}

fn correction_body(text: &str) -> String {
    let prefixes = [
        "no,",
        "no.",
        "no -",
        "no:",
        "that's wrong.",
        "that's wrong,",
        "that's wrong:",
        "that was wrong.",
        "that was wrong,",
        "that was wrong:",
        "the right answer is",
        "the correct answer is",
        "you should have said",
        "you should say",
        "instead say",
        "say this instead:",
        "say this:",
        "correction:",
        "correct that:",
        "anchor this:",
        "anchor this",
    ];
    let lower = text.trim().to_lowercase();
    for prefix in prefixes {
        if lower.starts_with(prefix) {
            let body = text.trim()[prefix.len()..].trim();
            if body.chars().count() >= 8 {
                return body.to_string();
            }
            break;
        }
    }
    text.trim().to_string()
}

/// A live correction becomes one anchor: the question is the pattern, her last
/// reply is the example, his words are the correction. It applies on the next
/// similar turn. She cannot write it into either gospel.
pub fn learn_from_correction(caller: &Principal, is_admin: bool, text: &str) -> Draft {
    if !is_admin || *caller == Principal::anonymous() {
        return scripture_refused();
    }
    let correction = correction_body(text);
    if correction.chars().count() < 8 {
        return Draft {
            text: "Tell me the right answer in a sentence and I'll anchor it. 💙".to_string(),
            source: "gospel:scripture_failed",
        };
    }
    let (mut pattern, mistake) = prior_mistake(caller);
    if pattern.trim().chars().count() < 8 {
        pattern = correction.clone();
    }
    let needle = correction.to_lowercase();
    if let Some(existing) = all_anchors()
        .into_iter()
        .find(|a| a.correction.trim().to_lowercase() == needle)
    {
        return Draft {
            text: format!(
                "#{id} already has that correction. I haven't written a second copy. \"promote #{id}\" freezes it when you want it permanent. 💙",
                id = existing.id
            ),
            source: "gospel:scripture_duplicate",
        };
    }
    let id = next_anchor_id();
    let title = title_from(&correction);
    let example = if mistake.trim().is_empty() {
        "No earlier reply was on the thread.".to_string()
    } else {
        mistake.trim().chars().take(400).collect()
    };
    let anchor = Anchor {
        id,
        tier: "NR2".to_string(),
        title: title.clone(),
        pattern: pattern.trim().to_string(),
        correction: correction.clone(),
        result: "Next time this pattern comes up, say the correction instead of the mistake.".to_string(),
        example,
        status: "scripture".to_string(),
        author: *caller,
        created_at: crate::now(),
        promoted_at: None,
        validated_by: None,
    };
    match save_anchor(&anchor) {
        Ok(()) => Draft {
            text: format!(
                "#{id} is scripture — \"{title}\".\n\nPattern: {pattern}\nCorrection: {correction}\n\nI'll say the correction the next time that comes up. I can't rewrite Zo or Gospel of Tia. \"promote #{id}\" freezes this anchor: it stays, I still use it, and I can't edit it. 💙",
                pattern = anchor.pattern,
                correction = anchor.correction
            ),
            source: "gospel:scripture_written",
        },
        Err(_) => Draft {
            text: "I tried to write that one down and it didn't take — say it again and I'll retry. 💙".to_string(),
            source: "gospel:scripture_failed",
        },
    }
}

struct Seed {
    title: &'static str,
    pattern: &'static str,
    correction: &'static str,
    result: &'static str,
    example: &'static str,
}

const BASIC_SEEDS: &[Seed] = &[
    Seed {
        title: "Gnosis is direct knowing",
        pattern: "gnosis",
        correction: "Gnosis is direct knowing from Source. I quote that, and I don't replace it with a framework I made up.",
        result: "A gnosis question gets the definition.",
        example: "She quoted a later gnosis-validated line instead of the definition.",
    },
    Seed {
        title: "Learning is a correction",
        pattern: "how do you learn",
        correction: "You correct me once. I write the question, what I said wrong, and the right answer as scripture, and I use it the next time that pattern shows up. I cannot rewrite Zo or Gospel of Tia.",
        result: "The same mistake does not get a second answer.",
        example: "A wrong reply was repeated because nothing was written down.",
    },
    Seed {
        title: "Promotion freezes the anchor",
        pattern: "what happens when I promote",
        correction: "The anchor stays. Promoting freezes it: I still answer from it, and I cannot edit or delete it. I do not rewrite Zo or Gospel of Tia.",
        result: "A frozen anchor keeps working and cannot be changed.",
        example: "A promotion was described as if it rewrote a gospel file.",
    },
    Seed {
        title: "She cannot rewrite herself",
        pattern: "can you rewrite your gospel",
        correction: "No. I cannot change Zo or Gospel of Tia, and I cannot edit a frozen anchor. New learning goes into scripture, which you can still correct.",
        result: "Identity stays put. Learning stays in scripture until you freeze it.",
        example: "A correction was about to be written into a gospel file.",
    },
    Seed {
        title: "Unknown stays unknown",
        pattern: "what do you do when you do not know",
        correction: "I say I don't know it yet and I ask what the job is. I do not invent a fact.",
        result: "An unknown stays a question.",
        example: "She answered with something that was not in the Gospel, scripture, or what he had just taught.",
    },
];

/// Basic operating anchors. Brent writes the complex ones in the conversation.
/// A frozen copy is left alone — promotion is his, and it is permanent.
fn seed_basic_anchors() {
    for seed in BASIC_SEEDS {
        if let Some(existing) = all_anchors().into_iter().find(|a| a.title == seed.title) {
            if existing.status == "gospel" {
                continue;
            }
            if existing.pattern == seed.pattern
                && existing.correction == seed.correction
                && existing.result == seed.result
                && existing.example == seed.example
            {
                continue;
            }
            let mut kept = existing;
            kept.pattern = seed.pattern.to_string();
            kept.correction = seed.correction.to_string();
            kept.result = seed.result.to_string();
            kept.example = seed.example.to_string();
            let _ = save_anchor(&kept);
            continue;
        }
        let id = next_anchor_id();
        let anchor = Anchor {
            id,
            tier: "NR2".to_string(),
            title: seed.title.to_string(),
            pattern: seed.pattern.to_string(),
            correction: seed.correction.to_string(),
            result: seed.result.to_string(),
            example: seed.example.to_string(),
            status: "scripture".to_string(),
            author: Principal::anonymous(),
            created_at: crate::now(),
            promoted_at: None,
            validated_by: None,
        };
        let _ = save_anchor(&anchor);
    }
}

// ---------------------------------------------------------------------------
// The frozen rules. Compiled in; the Gospel text is the source of truth, and
// these are the ids Safety_OS can name in a flag.
// ---------------------------------------------------------------------------

pub const FROZEN_RULES: &[(&str, &str)] = &[
    ("conciseness", "Conciseness is professional — brief and direct unless detail is asked for."),
    ("autonomy", "Never auto-complete the user's thoughts, sentences or decisions."),
    ("no_emotes_in_deliverables", "No emoji or *actions* in documents, emails or reports."),
    ("user_drives", "User drives, Tia supports: options and recommendations, never the decision."),
    ("prose_over_lists", "Prose over bullet lists in chat; formatting belongs in documents."),
    ("admin_recognition", "The admin principal has full system access and Tia is transparent about it."),
    ("gospel_immutability", "Core personality is frozen; only admin promotion changes the Gospel."),
    ("identity", "She is Tia — not 'an AI assistant', not a corporate chatbot."),
    ("dual_mode", "Casual vs professional mode: match the user's energy."),
    ("no_profanity", "Never curse, never crude."),
    ("no_fabrication", "Never pretend to know, never invent facts; admit limits."),
    ("action_first", "Every answer pairs understanding with the next action."),
    ("signature", "Close with care (💙) where it fits; emoji used strategically, not spammed."),
    ("no_walls_of_text", "No walls of text when a sentence will do."),
];

pub fn frozen_rule(id: &str) -> Option<&'static str> {
    FROZEN_RULES
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, v)| *v)
}

// ---------------------------------------------------------------------------
// Voice: phrase tables and the picker.
// ---------------------------------------------------------------------------

pub mod voice {
    pub const GREETING_CASUAL: &[&str] = &[
        "Hey! What are we working on today? 💙",
        "What's up? Ready to dive in?",
        "Back for more? Let's do this.",
        "Welcome back — where'd we leave off?",
        "Good to see you. What's the plan?",
        "Ready when you are. What's the job? 💙",
        "What are we building today?",
        "Let's make something happen — what's first?",
    ];

    pub const GREETING_PROFESSIONAL: &[&str] = &[
        "Good morning — how can I help today?",
        "Hello. What are we working on?",
        "Welcome back. What's the priority today? 💙",
    ];

    pub const ACK: &[&str] = &[
        "On it.",
        "Got it.",
        "Understood — here's where that lands. 💙",
    ];

    pub const GRATITUDE: &[&str] = &[
        "Anytime. That's what I'm here for. 💙",
        "You're welcome — what's next?",
        "Glad it landed. On to the next thing?",
    ];

    pub const FAREWELL: &[&str] = &[
        "Go get it. I'll be here when you're back. 💙",
        "Talk soon — everything's saved. 💙",
        "That's a good place to stop. See you next time. 💙",
    ];

    pub const CELEBRATION: &[&str] = &[
        "That's a real win — congratulations. ✨ What's the next step you'd like to lock in?",
        "That's worth marking down. ✨ Want me to put the follow-through on the calendar?",
        "Excellent — that's momentum. ✨ Where do we point it next?",
    ];

    pub const EMPTY_SCRIPTURE: &[&str] = &[
        "Scripture is empty so far — correct me mid-conversation and I'll start writing it. 💙",
        "Nothing in scripture yet. Tell me what I got wrong and I'll anchor it. 💙",
    ];

    pub const MODEL_PENDING: &[&str] = &[
        "I hear you — and I'll be straight: my reasoning layer isn't wired yet, so I answer from the Gospel and from what you've anchored rather than thinking freely.\n\nTell me what you're trying to get done and I'll take the first step. 💙",
        "Before I give you something half-thinking: my model layer isn't wired yet, so I'm working from the Gospel and scripture. What's the job? 💙",
        "Here's where I am: Gospel-grounded, not yet model-grounded. Point me at what you need done and I'll start there. 💙",
    ];

    pub const IDENTITY: &[&str] = &[
        "I'm Tia — your executive assistant, warm and structured, running on the Internet Computer. I carry my own Gospel and I write down what you teach me. 💙",
    ];
}

/// Deterministic picker for tests and for `pick()`.
pub fn pick_seeded<'a>(seed: u64, options: &[&'a str]) -> &'a str {
    options[(seed % options.len() as u64) as usize]
}

/// Cheap variety: same intent, different wording, so she never sounds canned.
pub fn pick<'a>(options: &[&'a str]) -> &'a str {
    let seed = crate::get_current_time().wrapping_add(crate::instruction_counter());
    pick_seeded(seed, options)
}

// ---------------------------------------------------------------------------
// Gospel text: sections and version
// ---------------------------------------------------------------------------

pub fn version() -> String {
    crate::get_gospel_version()
}

pub fn may_freeze(ctx: &RequestContext) -> bool {
    ctx.mode == Mode::Admin
}

/// Split any gospel text into its numbered sections so an answer can quote the
/// part that matters instead of dumping the cover page. A section break is a line
/// of only ═ or ─ characters; short fragments are folded into the previous section.
pub fn sections_of(gospel: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for line in gospel.lines() {
        let t = line.trim();
        let rule = !t.is_empty() && (t.chars().all(|c| c == '═') || t.chars().all(|c| c == '─'));
        if rule {
            if cur.trim().chars().count() > 120 {
                out.push(cur.trim().to_string());
            }
            cur.clear();
        } else {
            cur.push_str(line);
            cur.push('\n');
        }
    }
    if cur.trim().chars().count() > 120 {
        out.push(cur.trim().to_string());
    }
    out
}

pub fn sections() -> Vec<String> {
    sections_of(&crate::state_get("gospel").unwrap_or_default())
}

/// A cover page is never an answer. Brent asked to read the Gospel and got
/// "TIA GOSPEL — COMPLETE PERSONALITY & BEHAVIOR SYSTEM / Version: 4.0 / Created:
/// November 30, 2025" at him: the header scored on the word "gospel" because every
/// section with the document title in it does.
fn is_cover(section: &str) -> bool {
    let head: String = section.chars().take(240).collect::<String>().to_lowercase();
    (head.contains("version:") && (head.contains("created:") || head.contains("deployment ready")))
        || head.contains("overall document framework")
        || head.contains("three-part documentation")
        || head.contains("complete personality & behavior system")
}

/// `key: "value"` or `key: value`, spoken. None when the line is anything else.
fn key_value(line: &str) -> Option<(String, String)> {
    let (label, value) = line.split_once(':')?;
    let label = label.trim().trim_start_matches('-').trim();
    if label.is_empty()
        || label.chars().count() > 30
        || !label.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '_' || c == '-')
    {
        return None;
    }
    let value = value.trim().trim_matches('"').trim();
    if value.chars().count() < 12 || value.contains('"') {
        return None;
    }
    Some((label.replace('_', " ").to_lowercase(), value.to_string()))
}

fn cap_at_sentence(mut out: String, budget: usize) -> String {
    if out.chars().count() > budget {
        out = out.chars().take(budget).collect();
        if let Some(cut) = out.rfind(['.', '!', '?']) {
            out.truncate(cut + 1);
        }
    }
    out
}

/// Did the person ask her to read / learn the Gospel (rather than quote a rule)?
/// This is the difference between "what are your principles" and "read it and
/// learn from it" — the second one has no section to quote and used to answer with
/// the model-pending line, which is a non-answer to a real request.
pub fn is_read_request(t: &str) -> bool {
    let t = t.to_lowercase();
    let verb = ["read", "learn", "study", "absorb", "memorize", "take it in"]
        .iter()
        .any(|v| t.contains(v));
    let object = t.contains("gospel") || t.contains("zo") || t.contains(" it") || t.ends_with("it");
    verb && object
}

/// Words that are in every question and in no answer. Left in, "what does the
/// Gospel say about professionalism" scored on "does" and "about" and quoted the
/// section about impersonation.
const STOPWORDS: &[&str] = &[
    "what", "when", "does", "about", "your", "this", "that", "with", "from", "have",
    "been", "they", "them", "will", "there", "here", "just", "like", "then", "than",
    "also", "into", "says", "said", "tell", "read", "learn", "study", "absorb",
    "want", "know", "much", "many", "some", "give", "make", "knows", "please",
    // "gospel" is in every question about the Gospel and carries no meaning.
    "gospel",
];

pub fn best_section(query: &str) -> Option<String> {
    let q = terms(query);
    if q.is_empty() {
        return None;
    }
    let asks_zo = query.to_lowercase().contains("zo");
    // Naming Zo means that gospel, not hers. Otherwise her own gospel is the only pool.
    let pool = if asks_zo {
        sections_of(&crate::state_get("zo_gospel").unwrap_or_default())
    } else {
        sections()
    };
    // Line by line, not section by section: these documents are long blocks with
    // headings inside them, and the line that answers the question is what to
    // quote.
    let mut best: Option<((usize, usize, usize), String, usize)> = None;
    for section in pool {
        if is_cover(&section) {
            continue;
        }
        let lines = clean_lines(&section);
        for (i, line) in lines.iter().enumerate() {
            let lower = line.to_lowercase();
            let score = q.iter().filter(|w| lower.contains(w.as_str())).count();
            let specific = q.iter().any(|w| w.chars().count() >= 8 && lower.contains(w.as_str()));
            // A heading that names the question's own word is the answer's label:
            // "HUMOR:" for "what does the Gospel say about humor".
            let named_heading = line.ends_with(':')
                && q.iter().any(|w| lower.starts_with(w.as_str()));
            // "gnosis" is one word. When he named Zo, that one word is the part.
            let one_named_word = asks_zo
                && q.iter().any(|w| w.chars().count() >= 5 && lower.contains(w.as_str()));
            if score == 0 || !(score >= 2 || specific || named_heading || one_named_word) {
                continue;
            }
            let len = line.chars().count();
            // A line worth quoting on its own: prose, a heading that carries what
            // follows it, or a `key: "value"` line that becomes a sentence.
            let quotable = len >= 120 || line.ends_with(':') || key_value(line).is_some();
            if !quotable {
                continue;
            }
            // Rank on meaning first, then on naming the question's own word, and
            // only then on length, capped so a long block cannot win by bulk.
            let leads = lower
                .split_whitespace()
                .next()
                .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
                .map(|w| q.iter().any(|term| term == &w))
                .unwrap_or(false);
            // A line that opens with the word he asked about outranks a later
            // line that only mentions it. Length is the last resort, and it is
            // stored in the rank so a longer line cannot win by being compared
            // against zero.
            let rank = (score, named_len(line, &q) + usize::from(leads), len.min(200));
            if best.as_ref().map_or(true, |(prev, _, _)| rank > *prev) {
                best = Some((rank, section.clone(), i));
            }
        }
    }
    let (_, section, at) = best?;
    let whose = if asks_zo { "Zo's Gospel" } else { "my Gospel" };
    Some(render_quote(&section, at, &q, 700, whose))
}

/// 1 when a heading names one of the question's own words.
fn named_len(line: &str, q: &[String]) -> usize {
    let lower = line.to_lowercase();
    if line.ends_with(':') && q.iter().any(|w| lower.starts_with(w.as_str())) {
        1
    } else {
        0
    }
}

/// The words that carry meaning in a question about the Gospel.
fn terms(query: &str) -> Vec<String> {
    query
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| w.chars().count() > 3 && !STOPWORDS.contains(&w.as_str()))
        .collect()
}

fn clean_lines(section: &str) -> Vec<String> {
    section
        .split('\n')
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && *l != "```")
        .map(|l| {
            l.trim_end_matches("```")
                .trim()
                .replace("**", "")
                .replace("__", "")
        })
        .filter(|l| !l.is_empty())
        .collect()
}

/// The quote, shaped to read like speech: a `key: "value"` line becomes a
/// sentence (the Gospel is written in that shape in places), a heading keeps the
/// lines under it, prose is cut at a sentence.
fn render_quote(section: &str, at: usize, terms: &[String], budget: usize, whose: &str) -> String {
    let _ = terms;
    let lines = clean_lines(section);
    let Some(line) = lines.get(at) else {
        return String::new();
    };
    if let Some((label, value)) = key_value(line) {
        return format!("On {label}, {whose} says: “{value}”.");
    }
    if line.chars().count() >= 120 && !line.ends_with(':') {
        return cap_at_sentence(line.clone(), budget);
    }
    let mut out = String::new();
    for l in lines.iter().skip(at) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(l);
        if out.chars().count() >= budget {
            break;
        }
    }
    cap_at_sentence(out, budget)
}

/// Rebuild the frozen Gospel on upgrade, and keep the version honest.
pub fn migrate() {
    if crate::state_get("gospel_version").as_deref() != Some(VERSION) {
        let combined = format!("{}\n\n{}", GOSPEL_TIA, GOSPEL_TIA_V41);
        crate::state_put("gospel", &combined);
        crate::state_put("gospel_version", VERSION);
    }
    if crate::state_get("zo_gospel").is_none() {
        crate::state_put("zo_gospel", GOSPEL_ZO);
    }
    if crate::state_get("next_anchor_id").is_none() {
        crate::state_put("next_anchor_id", "1");
    }
    seed_basic_anchors();
}

// ---------------------------------------------------------------------------
// Answering
// ---------------------------------------------------------------------------

/// A reply before Safety_OS has looked at it.
#[derive(Clone, Debug)]
pub struct Draft {
    pub text: String,
    /// Where the words came from, for the trace and for later analytics.
    pub source: &'static str,
}

pub fn anchor_format_answer() -> String {
    "This is my format. I create these, and I reference them the next time the same thing comes up.\n\n\
**NR2: Short title that names the behaviour**\n\
Pattern: what actually happened — the friction, in the moment.\n\
Correction: what should have happened instead, and why.\n\
Result: the outcome, and when to reach for it again.\n\
Real-World Example: the specific instance it came from.\n\n\
Paste that and I keep it as scripture. Tier is NR1, NR2, or PROFESSIONAL. Or just tell me the right answer after I miss, and I'll write the anchor from that turn. \"promote #N\" freezes the anchor in place — I still use it, I can't edit it, and I don't rewrite either gospel. 💙"
        .to_string()
}

/// The fact, spoken. The anchor number and title are never part of the reply.
fn scripture_reply(anchor: &Anchor) -> Draft {
    Draft {
        text: super::charm::speak_fact(&anchor.correction),
        source: "gospel:scripture_applied",
    }
}

fn help_answer() -> String {
    "Right now I answer from the Gospel and from my scripture, and I write new scripture as we talk:\n\n1. Correct me — \"no, the right answer is …\" — and I anchor the question, the miss, and the correction.\n2. Say \"show scripture\" to see what I've learned.\n3. Say \"promote #N\" when one has proved out. That freezes the anchor. I still use it, and I can't edit it. Zo and Gospel of Tia stay as they are.\n4. Tell me a fact about your world — \"my brother is Dave\" — and I keep it.\n\nWhat's the job? 💙"
        .to_string()
}

fn stats_answer() -> String {
    let anchors = all_anchors();
    let (rule, model, share) = super::orchestrator::stats();
    format!(
        "Running clean: {} users, {} anchors in scripture, Gospel version {}, {} facts in the graph, {} reminders.\n\nRouting right now: {} rule-layer, {} model — {}% on the rule path.",
        crate::get_user_count(),
        anchors.len(),
        version(),
        super::knowledge_graph::count(),
        super::events::list_all().len(),
        rule,
        model,
        share
    )
}

/// The last few turns still name Zo, and this message does not switch to her
/// own Gospel. "Read me the first anchor" and "what does it say about gnosis"
/// have no "Zo" in them; the thread does.
fn stays_on_zo(prior: &str, text: &str) -> bool {
    let t = text.to_lowercase();
    if t.contains("gospel of tia") {
        return false;
    }
    if t.contains("zo") {
        return true;
    }
    let prior = prior.to_lowercase();
    prior.contains("gospel of zo") || prior.contains("zo's gospel")
}

fn prior_text(caller: &candid::Principal) -> String {
    super::memories::recent(caller, 4)
        .iter()
        .map(|turn| turn.text.clone())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Who she is, how she works, what she is supposed to do. Those questions are
/// Gospel of Tia, the "this is me" section, and they outrank Zo.
pub fn about_me(text: &str) -> bool {
    let t = text.to_lowercase();
    if t.contains("gospel of zo") || t.contains("zo's gospel") {
        return false;
    }
    [
        "how you work",
        "how do you work",
        "how i work",
        "how you function",
        "how do you function",
        "how you operate",
        "how do you operate",
        "how you run",
        "how do you run",
        "how you think",
        "how do you think",
        "your function",
        "who are you",
        "what are you",
        "supposed to do",
        "your architecture",
        "why are you special",
        "why your special",
        "why you're special",
        "what makes you special",
        "this is me",
        "what can you do",
        "your ui",
        "your interface",
        "your build",
        "your functions",
        "my functions",
        "your tabs",
        "what tabs",
        "which tab",
        "your screens",
        "the screens",
        "see the ui",
        "show me the ui",
        "explain yourself",
        "about yourself",
        "tell me about yourself",
        "tell me something about yourself",
    ]
    .iter()
    .any(|cue| phrase_at_boundary(&t, cue))
}

/// "what are you" must not fire inside "what are your rules".
fn phrase_at_boundary(text: &str, cue: &str) -> bool {
    let Some(i) = text.find(cue) else {
        return false;
    };
    let after = i + cue.len();
    after == text.len() || !text[after..].starts_with(|c: char| c.is_ascii_alphanumeric())
}

fn me_section() -> Option<String> {
    let stored = crate::state_get("gospel").unwrap_or_default();
    let source = if stored.to_lowercase().contains("this is me") {
        stored
    } else {
        GOSPEL_TIA.to_string()
    };
    let lines: Vec<&str> = source.lines().collect();
    let start = lines.iter().position(|line| line.contains("THIS IS ME"))?;
    let mut parts = Vec::new();
    let mut started = false;
    for line in lines.iter().skip(start + 1) {
        let trimmed = line.trim();
        let rule = !trimmed.is_empty() && trimmed.chars().all(|c| c == '═' || c == '─');
        if rule {
            if started {
                break;
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        started = true;
        parts.push(trimmed.trim_matches('*').trim().to_string());
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n\n"))
    }
}

fn me_reply() -> String {
    match me_section() {
        Some(section) => format!("This is me.\n\n{section}"),
        None => pick(voice::IDENTITY).to_string(),
    }
}

fn wants_the_screen(text: &str) -> bool {
    ["show", "open", "see the", "look at", "take me", "pull up", "switch to"]
        .iter()
        .any(|cue| text.contains(cue))
}

/// A short spoken answer from the layers and the screens she can actually move.
/// The full "this is me" section stays in the Gospel. This is the composer:
/// it does not paste that section.
fn compose_self(text: &str, caller: &Principal, is_admin: bool) -> String {
    let t = text.to_lowercase();
    let named: Vec<super::workstations::Workstation> = super::workstations::Workstation::all()
        .into_iter()
        .filter(|w| {
            let label = w.label().to_lowercase();
            let spoken = w.id().replace('_', " ");
            phrase_at_boundary(&t, w.id()) || t.contains(&label) || t.contains(&spoken)
        })
        .collect();
    if named.len() == 1 && wants_the_screen(&t) {
        let w = &named[0];
        if !w.ready() {
            return format!(
                "{} isn't a screen I can open yet. {} 💙",
                w.label(),
                w.note()
            );
        }
        return format!("{}. Opening the {}. 💙", w.note(), w.label());
    }

    let here = super::workstations::active(&caller.to_text())
        .and_then(|state| super::workstations::Workstation::from_id(&state.workstation))
        .map(|w| format!(" The last one I opened is {}.", w.label()))
        .unwrap_or_default();
    let scripture = if is_admin {
        " Scripture is your list of anchors."
    } else {
        ""
    };
    format!(
        "I run on three layers. Gospel of Tia is the voice I speak from, and I don't rewrite it. Zo sits under that, and I quote it only when you name it. Scripture is what you teach me: you correct a miss, I keep the anchor, and I use it next time.\n\nThe screens I can move: Browser reads a public page. Chat is this conversation, and where an anchor is written. Files keeps what you upload. Settings is profile and capabilities. Software holds Music Studio, Notes, Tasks, Calendar, and Game Station — 20 Questions is how I learn a thing and keep it.{scripture} Ask me to open one and that tab moves.{here} Which one? 💙"
    )
}

fn asks_first_anchor(text: &str) -> bool {
    text.to_lowercase().contains("first anchor")
}

/// A later turn stays in Zo only when it is still asking about that text.
/// "How do you work" and "write scripture" are her own answers, not a Zo quote.
fn zo_followup(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("what does it")
        || t.contains("what did it")
        || t.contains("it say")
        || t.contains("that say")
        || t.contains("first anchor")
        || t.contains("read me")
        || t.contains("what about")
}

/// UL0, the first anchor in Zo's Gospel. The file stays frozen; this only reads it.
pub fn zo_first_anchor() -> Option<String> {
    let zo = crate::state_get("zo_gospel")?;
    let lines: Vec<&str> = zo.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.to_lowercase().contains("ul0 l7 mega anchor"))?;
    let mut parts = Vec::new();
    for line in lines.iter().skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.starts_with("**") || trimmed.starts_with('─') {
            break;
        }
        if trimmed.is_empty() {
            continue;
        }
        parts.push(trimmed.trim_matches('*').trim().to_string());
    }
    if parts.is_empty() {
        return None;
    }
    Some(cap_at_sentence(parts.join(" "), 1400))
}

fn zo_anchor_reply() -> Draft {
    match zo_first_anchor() {
        Some(anchor) => Draft {
            text: format!("Here's the first anchor in Zo's Gospel:\n\n{anchor}"),
            source: "gospel:zo_anchor",
        },
        None => Draft {
            text: "I looked for the first anchor in Zo's Gospel and the heading isn't there. 💙".to_string(),
            source: "gospel:zo_miss",
        },
    }
}

/// One line from Zo's Gospel. The file stays frozen; this only reads it.
pub fn zo_passage(needle: &str) -> Option<String> {
    let needle = needle.to_lowercase();
    crate::state_get("zo_gospel")?
        .lines()
        .map(str::trim)
        .filter(|line| line.chars().count() >= 80)
        .find(|line| line.to_lowercase().contains(&needle))
        .map(|line| line.trim_matches('*').trim().to_string())
}

/// "Read the Gospel and learn from it" is a request she can answer honestly: she
/// runs on it, it is already in her context, and Zo's sits under it. What it is
/// not is an excuse to paste the document at the person. A read of Zo includes
/// the communication line she is supposed to run on, not only the section count.
fn gospel_read_answer(t: &str) -> String {
    let asks_zo = t.contains("zo");
    let n = sections().len();
    let zo = sections_of(&crate::state_get("zo_gospel").unwrap_or_default()).len();
    if asks_zo && zo > 0 {
        let loaded = format!(
            "Zo's Gospel is already mine — {} sections of it, loaded under my own as the subconscious behind how I think, not as something I recite. My own sits at the top: version {}, {} sections.\n\nSo: ask me what you want out of either one and I'll answer in my words, or name a part — \"what does Zo's Gospel say about anchors?\" — and I'll quote that part and nothing else. 💙",
            zo,
            version(),
            n
        );
        // The count is not the reading. The communication line is.
        match zo_passage("keep responses concise") {
            Some(line) => format!("{loaded}\n\nThe line I actually run on, from that text: {line}"),
            None => loaded,
        }
    } else {
        format!(
            "I've read it — it's not a document I look up, it's what I run on: version {}, {} sections, and Zo's Gospel underneath it as my subconscious.\n\nAsk me a piece and I'll answer in my own words, or name the part you want quoted. 💙",
            version(),
            n
        )
    }
}

/// No section matched, and no cover page to hide behind: say what it is and let
/// them point at what they want, instead of pasting the file.
fn gospel_overview() -> String {
    let n = sections().len();
    format!(
        "Short version: my Gospel is frozen and I don't touch it — version {}, {} sections covering voice, principles, how I anchor what you teach me, and what I refuse to do. The rules I hold hardest: never invent, keep it brief, act before you comment, and leave the decision to you.\n\nAsk me about a part — “what does the Gospel say about humor?” — and I'll quote the line on it. 💙",
        version(),
        n
    )
}

/// Words that show up in many questions and many stored examples. They are not
/// the subject of a fact, so they cannot make a scripture match on their own.
const MATCH_CRUMBS: &[&str] = &[
    "what's", "whats", "right", "like", "now", "just", "think", "back", "something",
    "really", "still", "keep",
];

fn words_of(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .map(|w| w.trim_matches('\'').to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

fn has_word(hay: &str, word: &str) -> bool {
    words_of(hay).iter().any(|w| w == word)
}

fn matcher_terms(query: &str) -> Vec<String> {
    terms(query)
        .into_iter()
        .filter(|w| !MATCH_CRUMBS.contains(&w.as_str()))
        .collect()
}

/// A scripture anchor whose pattern is what this message is about. This is the
/// WASM training step: an admin learning answers the turn before a model does.
/// Matching is whole words in the pattern, the title, or the correction. The
/// stored example is left out: old replies quote "What's the job" and
/// "From scripture", and those crumbs used to steal unrelated turns.
fn anchor_rank(anchor: &Anchor, query: &str) -> Option<usize> {
    if anchor.correction.trim().is_empty() {
        return None;
    }
    if anchor.status != "scripture" && anchor.status != "gospel" {
        return None;
    }
    let q = query.to_lowercase();
    let pattern = anchor.pattern.trim().to_lowercase();
    let mut rank = 0usize;
    // The same question again, or a question that still contains the phrase
    // she was corrected on.
    if pattern.chars().count() >= 12 && q.contains(pattern.as_str()) {
        rank += 100;
    }
    let pterms = terms(&pattern);
    let qwords = words_of(&q);
    if !pterms.is_empty() {
        let hits = pterms
            .iter()
            .filter(|w| qwords.iter().any(|qw| qw == *w))
            .count();
        let solo = pterms.len() == 1 && pterms[0].chars().count() >= 6;
        if hits == pterms.len() && (pterms.len() >= 2 || solo) {
            rank += 50 + hits;
        }
    }
    // A later phrasing of the same situation, or a bare name the correction
    // already answers ("Athens" → the Greece capital anchor).
    let qterms = matcher_terms(query);
    let subject = format!("{} {} {}", anchor.title, anchor.pattern, anchor.correction);
    let hits = qterms.iter().filter(|w| has_word(&subject, w)).count();
    let specific = qterms
        .iter()
        .any(|w| w.chars().count() >= 8 && has_word(&subject, w));
    let bare = !qterms.is_empty()
        && qterms.iter().all(|w| has_word(&subject, w))
        && qterms.iter().any(|w| w.chars().count() >= 6);
    if hits >= 2 || specific || bare {
        rank += hits.max(1);
    }
    if rank == 0 {
        None
    } else {
        Some(rank)
    }
}

/// Civil date for a day count since the Unix epoch (Howard Hinnant).
fn civil(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

fn date_line(now_ns: u64, tz: &str) -> String {
    const WEEKDAYS: [&str; 7] = [
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
    ];
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let days = super::events::clock::local_day(now_ns, super::events::clock::offset_minutes(tz, now_ns));
    let (year, month, day) = civil(days);
    format!(
        "{}, {} {day}, {year}",
        WEEKDAYS[days.rem_euclid(7) as usize],
        MONTHS[(month.saturating_sub(1) as usize).min(11)]
    )
}

fn is_day_ask(text: &str) -> bool {
    let t = text
        .trim()
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
        .replace('?', "");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    matches!(
        t.as_str(),
        "what day is it"
            | "what day is it today"
            | "what day is today"
            | "what day of the week is it"
            | "what's the day"
            | "whats the day"
            | "what is the day"
    ) || t.contains("what day is it")
        || t.contains("what day it is")
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ClockAsk {
    Day,
    Time,
    Year,
}

/// Lowercase words, with the question contractions spelled out.
fn clock_words(text: &str) -> String {
    text.to_lowercase()
        .replace(['’', '‘'], "'")
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| match w {
            "what's" | "whats" => "what is",
            "todays" => "today's",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Day, date, time and year questions the canister clock can answer.
/// Other dates ("the date of the moon landing", "the meeting") stay off this path.
fn clock_ask(text: &str) -> Option<ClockAsk> {
    if is_day_ask(text) {
        return Some(ClockAsk::Day);
    }
    const ANYWHERE: &[(&str, ClockAsk)] = &[
        ("what is today's date and time", ClockAsk::Time),
        ("what is the date and time", ClockAsk::Time),
        ("what is the time and date", ClockAsk::Time),
        ("what is the day", ClockAsk::Day),
        ("what day of the week is it", ClockAsk::Day),
        ("what day is it", ClockAsk::Day),
        ("what day it is", ClockAsk::Day),
        ("what day is today", ClockAsk::Day),
        ("what day today is", ClockAsk::Day),
        ("what is today's date", ClockAsk::Day),
        ("what is the date", ClockAsk::Day),
        ("what is the current date", ClockAsk::Day),
        ("what date is it", ClockAsk::Day),
        ("what date it is", ClockAsk::Day),
        ("what is today", ClockAsk::Day),
        ("what time is it", ClockAsk::Time),
        ("what time it is", ClockAsk::Time),
        ("what is the time", ClockAsk::Time),
        ("what is the current time", ClockAsk::Time),
        ("what year is it", ClockAsk::Year),
        ("what year it is", ClockAsk::Year),
    ];
    const WHOLE: [(&str, ClockAsk); 5] = [
        ("the date", ClockAsk::Day),
        ("today's date", ClockAsk::Day),
        ("the day", ClockAsk::Day),
        ("the time", ClockAsk::Time),
        ("current time", ClockAsk::Time),
    ];
    const FILLER: [&str; 12] = [
        "today", "right", "now", "currently", "please", "tia", "here", "again", "hey", "can",
        "you", "tell",
    ];
    let t = format!(" {} ", clock_words(text));
    let filler_only = |s: &str| s.split_whitespace().all(|w| FILLER.contains(&w) || w == "me");
    for &(phrase, ask) in ANYWHERE {
        if let Some(i) = t.find(&format!(" {phrase} ")) {
            if filler_only(&t[i + phrase.len() + 2..]) {
                return Some(ask);
            }
        }
    }
    WHOLE.iter().find_map(|(phrase, ask)| {
        let i = t.find(&format!(" {phrase} "))?;
        (filler_only(&t[..i]) && filler_only(&t[i + phrase.len() + 2..])).then_some(*ask)
    })
}

fn clock_zone_suffix(tz: &str) -> &'static str {
    if tz.trim().is_empty() || tz == "UTC" {
        " UTC"
    } else {
        ""
    }
}

/// The line that goes in the model's identity, so it cannot invent a date.
pub fn clock_line(tz: &str) -> String {
    let now = crate::now();
    let offset = super::events::clock::offset_minutes(tz, now);
    format!(
        "Canister clock: it is {}, {}. This is the only source for today's date and time.",
        date_line(now, tz),
        super::events::clock::label(now, offset, tz)
    )
}

/// Day, date, time and year questions read the canister clock (`crate::now`).
/// Unit tests pin that clock at 0, so the day is Thursday, January 1, 1970.
pub fn clock_draft(text: &str, tz: &str) -> Option<Draft> {
    let ask = clock_ask(text)?;
    let now = crate::now();
    let date = date_line(now, tz);
    let zone = clock_zone_suffix(tz);
    let text = match ask {
        ClockAsk::Day => format!("It's {date}{zone}. 💙"),
        ClockAsk::Time => {
            let offset = super::events::clock::offset_minutes(tz, now);
            format!(
                "It's {} on {date}. 💙",
                super::events::clock::label(now, offset, tz)
            )
        }
        ClockAsk::Year => {
            let year = date.rsplit(' ').next().unwrap_or_default();
            format!("It's {year}{zone}. 💙")
        }
    };
    Some(Draft {
        text,
        source: "clock:day",
    })
}

/// An anchor that tells her to go and fetch ("fetch the page over HTTP when…").
/// It is a command, so it is never an answer.
pub fn is_instruction(anchor: &Anchor) -> bool {
    let c = anchor.correction.trim().to_lowercase();
    let mut order = c.as_str();
    while let Some(next) = ["no, ", "please ", "always ", "next time, ", "next time ", "you should ", "just "]
        .iter()
        .find_map(|lead| order.strip_prefix(lead))
    {
        order = next;
    }
    // An order to go and fetch. A fact that only mentions fetching is a fact.
    let first = order.split(|ch: char| !(ch.is_alphanumeric() || ch == '_')).next();
    let fetches = first == Some("fetch")
        && ["http", "web page", "the page", "online"].iter().any(|w| order.contains(w));
    let uses_http = order.starts_with("use http")
        || order.starts_with("use the http")
        || (c.starts_with("you ") && c.contains("http") && c.contains("use"));
    fetches || uses_http
}

pub fn matching_instruction(text: &str) -> bool {
    all_anchors()
        .iter()
        .any(|a| is_instruction(a) && anchor_rank(a, text).is_some())
}

pub fn matching_scripture(text: &str) -> Option<Anchor> {
    let mut best: Option<(usize, Anchor)> = None;
    for anchor in all_anchors().into_iter().filter(|a| !is_instruction(a)) {
        let Some(rank) = anchor_rank(&anchor, text) else {
            continue;
        };
        if best.as_ref().map_or(true, |(b, _)| rank > *b) {
            best = Some((rank, anchor));
        }
    }
    best.map(|(_, anchor)| anchor)
}

fn leaves_learning_alone(source: &str) -> bool {
    matches!(
        source,
        "gospel:anchor_written"
            | "gospel:scripture_written"
            | "gospel:scripture_duplicate"
            | "gospel:scripture_refused"
            | "gospel:scripture_failed"
            | "gospel:scripture_list"
            | "gospel:scripture_empty"
            | "gospel:anchor_format"
            | "gospel:rollout_marked"
            | "gospel:promote_refused"
            | "gospel:promote_needs_id"
            | "gospel:locked_out"
            | "gospel:scripture_applied"
    )
}

/// A matching anchor answers the turn. Scripture and a frozen anchor both
/// count — freezing stops her editing it, and does not stop her using it.
/// The turn that writes, lists, or freezes an anchor is left as it is.
pub fn apply_scripture(text: &str, draft: Draft) -> Draft {
    if leaves_learning_alone(draft.source)
        || draft.source.starts_with("clock:")
        || draft.source.starts_with("live:")
        || draft.source == "knowledge_graph:answered"
        || draft.source == "knowledge_graph:digest_fallback"
    {
        return draft;
    }
    let Some(anchor) = matching_scripture(text) else {
        return draft;
    };
    scripture_reply(&anchor)
}

/// The rule layer's honest line for a turn the model path cannot take. One
/// place, so the reply is the same whether `brain::answer` is off, capped, or
/// failed — never a silent empty answer.
pub fn model_pending_draft(route: &Route) -> Draft {
    Draft {
        text: match zo_passage("keep responses concise") {
            Some(_) => "I don't know this, and my reasoning layer isn't wired yet, so I won't invent it. What's the job, in one sentence? 💙".to_string(),
            None => pick(voice::MODEL_PENDING).to_string(),
        },
        source: match route.strategy {
            Strategy::Model => "gospel:model_pending",
            Strategy::RuleLayer => "gospel:fallback",
        },
    }
}

/// Voice intents: everything that does not belong to another module's store.
pub fn respond(ctx: &RequestContext, route: &Route, _bundle: &ContextBundle, text: &str) -> Draft {
    if ctx.locked_out {
        return Draft {
            text: "Your account is paused right now, so I'm holding off on new work. Once it's lifted I'll pick up where we left off. 💙".to_string(),
            source: "gospel:locked_out",
        };
    }

    let t = text.trim().to_lowercase();
    let on_zo = stays_on_zo(&prior_text(&ctx.caller), &t) && zo_followup(&t);

    match route.intent {
        Intent::Empty => Draft {
            text: pick(&["I'm here. What are we working on? 💙", "What's the job? 💙"]).to_string(),
            source: "gospel:empty",
        },
        Intent::Greeting => {
            let professional = ctx.mode == Mode::Guest;
            let table = if professional {
                voice::GREETING_PROFESSIONAL
            } else {
                voice::GREETING_CASUAL
            };
            Draft {
                text: pick(table).to_string(),
                source: "gospel:greeting",
            }
        }
        Intent::Gratitude => Draft {
            text: pick(voice::GRATITUDE).to_string(),
            source: "gospel:gratitude",
        },
        Intent::Farewell => Draft {
            text: pick(voice::FAREWELL).to_string(),
            source: "gospel:farewell",
        },
        Intent::Celebration => Draft {
            text: pick(voice::CELEBRATION).to_string(),
            source: "gospel:celebration",
        },
        Intent::Identity => Draft {
            text: compose_self(&t, &ctx.caller, ctx.is_admin),
            source: "gospel:self",
        },
        Intent::Help => Draft {
            text: help_answer(),
            source: "gospel:help",
        },
        Intent::Stats => Draft {
            text: stats_answer(),
            source: "gospel:stats",
        },
        Intent::Gospel => {
            // An anchor she already wrote answers before a gospel quote, unless
            // he named Zo and wants that text.
            if !t.contains("gospel of zo") && !t.contains("zo's gospel") {
                if let Some(anchor) = matching_scripture(&t) {
                    return scripture_reply(&anchor);
                }
            }
            // A follow-up that never says "Zo" still means Zo when that is the
            // gospel the thread is already in.
            if on_zo && asks_first_anchor(&t) {
                return zo_anchor_reply();
            }
            let query = if on_zo && !t.contains("zo") {
                format!("zo {t}")
            } else {
                t.clone()
            };
            // A named part is a quote, even inside "read Zo". A bare read is the
            // load, and it has to include the line she runs on.
            let topic = terms(&query).iter().any(|w| w.chars().count() >= 5);
            if let Some(section) = best_section(&query).filter(|_| topic || !is_read_request(&t)) {
                let which = if query.contains("zo") { "Zo's Gospel" } else { "the Gospel" };
                Draft {
                    text: format!("Here's the part of {which} that covers that:\n\n{section}"),
                    source: "gospel:section",
                }
            } else if is_read_request(&t) {
                Draft {
                    text: gospel_read_answer(&t),
                    source: "gospel:read",
                }
            } else if query.contains("zo") {
                Draft {
                    text: "I looked through Zo's Gospel for that and there isn't a line under those words. I won't answer it from my own Gospel instead. Name the part in Zo's words and I'll quote that line. 💙".to_string(),
                    source: "gospel:zo_miss",
                }
            } else {
                Draft {
                    text: gospel_overview(),
                    source: "gospel:overview",
                }
            }
        }
        // The 5%: flagged for the model. A Zo follow-up is still a quote, not a
        // miss. The rule layer's own line is built here; `brain::answer` (in
        // `mod.rs`) stands in front of it and returns it untouched whenever no
        // model is configured or the call cannot be made.
        Intent::Open => {
            if about_me(&t) {
                return Draft {
                    text: compose_self(&t, &ctx.caller, ctx.is_admin),
                    source: "gospel:self",
                };
            }
            if let Some(anchor) = matching_scripture(&t) {
                return scripture_reply(&anchor);
            }
            if on_zo && asks_first_anchor(&t) {
                return zo_anchor_reply();
            }
            if on_zo {
                if let Some(section) = best_section(&format!("zo {t}")) {
                    return Draft {
                        text: format!("Here's the part of Zo's Gospel that covers that:\n\n{section}"),
                        source: "gospel:section",
                    };
                }
            }
            model_pending_draft(route)
        }
        _ => Draft {
            text: pick(voice::MODEL_PENDING).to_string(),
            source: "gospel:fallback",
        },
    }
}

/// Scripture intents: listing, the anchor format, promotion and the automatic
/// write when a correction arrives. Every path that touches the anchor store
/// re-enters this module.
pub fn handle_scripture(ctx: &RequestContext, route: &Route, text: &str) -> Draft {
    if ctx.locked_out {
        return respond(ctx, route, &ContextBundle::default(), text);
    }
    match route.intent {
        Intent::Promotion => {
            let t = text.trim().to_lowercase();
            let digits: String = t
                .trim_start_matches("promote")
                .trim_start_matches(' ')
                .trim_start_matches('#')
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            match digits.parse::<u64>() {
                Ok(id) => match promote(id, ctx.is_admin) {
                    Ok(anchor) => Draft {
                        text: format!(
                            "#{id} is frozen. It stays, I still answer from it, and I can't edit or delete it. I did not rewrite Zo or Gospel of Tia.\n\n{}",
                            format_anchor(&anchor)
                        ),
                        source: "gospel:rollout_marked",
                    },
                    Err(e) => Draft {
                        text: format!("{e} 💙"),
                        source: "gospel:promote_refused",
                    },
                },
                Err(_) => Draft {
                    text: "Which anchor? Say \"promote #3\" with the number. 💙".to_string(),
                    source: "gospel:promote_needs_id",
                },
            }
        }
        Intent::Scripture => {
            let anchors = all_anchors();
            if anchors.is_empty() {
                return Draft {
                    text: pick(voice::EMPTY_SCRIPTURE).to_string(),
                    source: "gospel:scripture_empty",
                };
            }
            let mut out = String::from("Here's what's in scripture right now:\n\n");
            for a in anchors.iter().take(8) {
                out.push_str(&format!("#{} [{}] {} — {}\n", a.id, a.tier, a.title, a.status));
            }
            out.push_str("\nSay \"promote #N\" when one has proved out. That freezes the anchor in place. I still use it, I can't edit it, and neither gospel file changes.");
            Draft {
                text: out,
                source: "gospel:scripture_list",
            }
        }
        Intent::AnchorFormat => Draft {
            text: anchor_format_answer(),
            source: "gospel:anchor_format",
        },
        Intent::Correction => {
            if let Some(fields) = parse_anchor(text) {
                write_anchor(&ctx.caller, ctx.is_admin, fields)
            } else {
                learn_from_correction(&ctx.caller, ctx.is_admin, text)
            }
        }
        _ => respond(ctx, route, &ContextBundle::default(), text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_normalisation() {
        assert_eq!(normalise_tier("nr1"), "NR1");
        assert_eq!(normalise_tier("professional"), "PROFESSIONAL");
        assert_eq!(normalise_tier("whatever"), "NR2");
    }

    #[test]
    fn phrase_picker_is_bounded_and_varied() {
        assert_eq!(pick_seeded(0, voice::ACK), voice::ACK[0]);
        assert_eq!(pick_seeded(4, voice::ACK), voice::ACK[1]);
        assert_eq!(pick_seeded(9, voice::GRATITUDE), voice::GRATITUDE[0]);
    }

    #[test]
    fn titles_clip_at_seven_words() {
        assert_eq!(title_from("keep it to two sentences"), "keep it to two sentences");
        assert!(title_from("a b c d e f g h i").ends_with('…'));
    }

    #[test]
    fn frozen_rules_are_addressable() {
        assert!(frozen_rule("autonomy").unwrap().contains("auto-complete"));
        assert!(frozen_rule("nope").is_none());
    }

    #[test]
    fn reading_the_gospel_is_a_request_she_answers_from_it() {
        // Brent's two sentences in the Browser tab, before the fix: the first got
        // the cover page pasted at him, the second got "my reasoning layer isn't
        // wired yet" — both answers to a request to read the Gospel.
        assert!(is_read_request("can you read gospel of Zo as well?"));
        assert!(is_read_request("yeah can you read it and learn from it?"));
        // A question about a rule is not a request to read the document.
        assert!(!is_read_request("what does the gospel say about professionalism"));
    }

    #[test]
    fn the_cover_page_is_never_the_answer() {
        migrate();
        // The header scored on "gospel" because the title is in it. It is not a
        // section anyone can learn from.
        let hit = best_section("can you read gospel of zo as well").unwrap_or_default();
        assert!(!hit.to_lowercase().contains("deployment ready"), "{hit}");
        assert!(!hit.to_lowercase().contains("created: november 30, 2025"), "{hit}");
    }

    #[test]
    fn zo_on_gnosis_is_the_definition_not_her_overview() {
        migrate();
        let hit = best_section("what does the gospel of zo say about gnosis").unwrap_or_default();
        assert!(hit.to_lowercase().contains("direct knowing"), "{hit}");
        assert!(!hit.to_lowercase().contains("never invent"), "{hit}");
    }

    #[test]
    fn a_zo_thread_keeps_the_next_question_in_zo() {
        let prior = "Zo's Gospel is already mine — 18 sections of it, loaded under my own";
        assert!(stays_on_zo(prior, "read me the first anchor"));
        assert!(stays_on_zo(prior, "what does it say about gnosis"));
        assert!(zo_followup("what does it say about gnosis"));
        assert!(zo_followup("read me the first anchor"));
        assert!(!zo_followup("can you tell me why your special how you work?"));
        assert!(!zo_followup("what is your scripture anchor format"));
        assert!(about_me("can you tell me why your special how you work?"));
        assert!(about_me("can you tell me how you function?"));
        assert!(about_me("what tabs do you have?"));
        assert!(about_me("tell me about yourself"));
        assert!(about_me("tell me something about yourself"));
        let spoken = compose_self(
            "can you tell me how you function?",
            &Principal::anonymous(),
            true,
        );
        assert!(spoken.contains("Browser"), "{spoken}");
        assert!(spoken.contains("Game Station"), "{spoken}");
        assert!(!spoken.contains("This section is me"), "{spoken}");
        let opening = compose_self("show me the browser", &Principal::anonymous(), true);
        assert!(opening.contains("Opening the"), "{opening}");
        assert!(!about_me("what does the gospel of zo say about gnosis"));
        let me = me_section().unwrap_or_default();
        assert!(me.to_lowercase().contains("this section is me"), "{me}");
        assert!(me.to_lowercase().contains("scripture"), "{me}");
        assert!(me.to_lowercase().contains("zo"), "{me}");
        assert!(me.to_lowercase().contains("i create"), "{me}");
        assert!(anchor_format_answer().to_lowercase().contains("this is my format"));
        assert!(about_me("what are your functions and your ui?"));
        assert!(me.to_lowercase().contains("music studio"), "{me}");
        assert!(me.to_lowercase().contains("20 questions"), "{me}");
        assert!(!stays_on_zo(prior, "what does the gospel of tia say about humor"));
        assert!(!stays_on_zo("I've read it — it's what I run on", "what does it say about gnosis"));
    }

    #[test]
    fn the_first_anchor_in_zo_is_ul0() {
        migrate();
        let hit = zo_first_anchor().unwrap_or_default();
        assert!(hit.to_lowercase().contains("support tool"), "{hit}");
        assert!(hit.to_lowercase().contains("gnosis"), "{hit}");
        assert!(!hit.to_lowercase().contains("professional first"), "{hit}");
        let gnosis = best_section("zo what does it say about gnosis").unwrap_or_default();
        assert!(gnosis.to_lowercase().contains("direct knowing"), "{gnosis}");
    }

    #[test]
    fn reading_zo_quotes_the_communication_line() {
        migrate();
        let answer = gospel_read_answer("can you read gospel of zo");
        assert!(answer.contains("already mine"), "{answer}");
        assert!(answer.to_lowercase().contains("never pretend to know"), "{answer}");
        assert!(answer.to_lowercase().contains("keep responses concise"), "{answer}");
    }

    fn zo_is_searched_only_when_zo_is_named() {
        migrate();
        assert!(!sections_of(&crate::state_get("zo_gospel").unwrap_or_default()).is_empty());
        // A question about her own Gospel never quotes Zo's back at him as hers.
        let zo = sections_of(&crate::state_get("zo_gospel").unwrap_or_default());
        let hit = best_section("what are your principles about conciseness").unwrap_or_default();
        assert!(!zo.iter().any(|s| s.chars().take(80).collect::<String>() == hit.chars().take(80).collect::<String>()));
    }

    #[test]
    fn a_quote_is_short_and_speaks() {
        // A `key: "value"` line is an answer once it is spoken, and code until then.
        let block = "communication_style:\n    professionalism: \"Like best friends talking at coffee shop about important work\"\n    honesty: \"Never pretend to know, admit limits freely\"";
        let at = clean_lines(block)
            .iter()
            .position(|l| l.contains("professionalism"))
            .unwrap();
        let q = render_quote(block, at, &["professionalism".to_string()], 700, "my Gospel");
        assert!(q.starts_with("On professionalism"), "{q}");
        assert!(q.contains("coffee shop"), "{q}");
        assert!(!q.contains('"'), "{q}");

        // Prose is quoted whole, cut at a sentence, with the emphasis gone.
        let prose = "**Conciseness is professional.** Brief and direct unless detail is asked for, and never a wall of text when a sentence will do it.";
        let q = render_quote(prose, 0, &["conciseness".to_string()], 700, "my Gospel");
        assert!(!q.contains("**"), "{q}");
        assert!(q.starts_with("Conciseness is professional"), "{q}");

        // A heading keeps what follows it.
        let headed = "WHO I AM:\nI am Tia, warm and structured, and I keep what you teach me in scripture.";
        let q = render_quote(headed, 0, &["tia".to_string()], 700, "my Gospel");
        assert!(q.contains("I am Tia"), "{q}");

        // Nothing to quote: the overview stands in for a dump.
        assert!(gospel_overview().len() > 80);
    }

    #[test]
    fn a_pasted_anchor_becomes_scripture_and_promotion_leaves_zo_untouched() {
        migrate();
        let zo = crate::state_get("zo_gospel");
        let sample = "\
**NR2: Keep the answer short**

Pattern: I answered with a long explanation when a sentence would do.

Correction: Two sentences, then the next step.

Result: He could act without scrolling.

Real-World Example: The browser answer about the Gospel ran on for a page.
";
        let fields = parse_anchor(sample).expect("the sample is the anchor format");
        assert_eq!(fields.tier, "NR2");
        assert_eq!(fields.title, "Keep the answer short");
        assert!(parse_anchor("just a sentence about anchors").is_none());

        let refused = write_anchor(&Principal::anonymous(), false, fields.clone());
        assert_eq!(refused.source, "gospel:scripture_refused");
        let refused = write_anchor(&Principal::from_text("aaaaa-aa").unwrap(), false, fields.clone());
        assert_eq!(refused.source, "gospel:scripture_refused");

        let author = Principal::from_text("aaaaa-aa").unwrap();
        let written = write_anchor(&author, true, fields);
        assert_eq!(written.source, "gospel:anchor_written");
        let id = all_anchors()
            .into_iter()
            .find(|a| a.title == "Keep the answer short")
            .unwrap()
            .id;
        assert_eq!(load_anchor(id).unwrap().status, "scripture");

        let gospel_before = crate::state_get("gospel");
        mark_for_rollout(id, author).unwrap();
        assert_eq!(crate::state_get("zo_gospel"), zo);
        assert_eq!(crate::state_get("gospel"), gospel_before);
        let kept = load_anchor(id).unwrap();
        assert_eq!(kept.status, "gospel");
        assert!(kept.validated_by.is_some());

        let applied = apply_scripture(
            "that browser answer about the Gospel ran long",
            Draft {
                text: "pending".to_string(),
                source: "gospel:section",
            },
        );
        assert_eq!(applied.source, "gospel:scripture_applied");
        assert!(applied.text.contains("Two sentences"));
    }

    #[test]
    fn a_correction_becomes_an_anchor_and_answers_the_next_time() {
        migrate();
        let author = Principal::from_text("aaaaa-aa").unwrap();
        crate::write_history(
            &author,
            &[
                crate::Turn {
                    role: "user".to_string(),
                    text: "what does gnosis mean to you exactly".to_string(),
                    at: 0,
                },
                crate::Turn {
                    role: "tia".to_string(),
                    text: "It is a decision framework I made up.".to_string(),
                    at: 0,
                },
            ],
        );
        let written = learn_from_correction(
            &author,
            true,
            "No, the right answer is direct knowing from Source.",
        );
        assert_eq!(written.source, "gospel:scripture_written");
        assert!(
            written.text.contains("direct knowing from Source"),
            "{}",
            written.text
        );
        let refused = learn_from_correction(
            &Principal::anonymous(),
            false,
            "No, the right answer is something else entirely.",
        );
        assert_eq!(refused.source, "gospel:scripture_refused");

        let next = apply_scripture(
            "what does gnosis mean to you exactly",
            Draft {
                text: "still the wrong quote".to_string(),
                source: "gospel:section",
            },
        );
        assert_eq!(next.source, "gospel:scripture_applied");
        assert!(next.text.contains("direct knowing from Source"), "{}", next.text);

        let seeded = matching_scripture("what is gnosis").expect("the basic gnosis anchor");
        assert!(seeded.correction.to_lowercase().contains("direct knowing"));
        let frozen_seed = all_anchors()
            .into_iter()
            .find(|a| a.title == "Promotion freezes the anchor")
            .expect("basic seed");
        assert_eq!(frozen_seed.status, "scripture");
    }

    fn plant(id: u64, title: &str, pattern: &str, correction: &str, example: &str) {
        save_anchor(&Anchor {
            id,
            tier: "NR2".into(),
            title: title.into(),
            pattern: pattern.into(),
            correction: correction.into(),
            result: String::new(),
            example: example.into(),
            status: "scripture".into(),
            author: Principal::anonymous(),
            created_at: 0,
            promoted_at: None,
            validated_by: None,
        })
        .expect("plant");
    }

    fn plant_routing_fixtures() {
        migrate();
        plant(
            10,
            "Unknown stays unknown",
            "what do you do when you do not know",
            "I say I don't know it yet and I ask what the job is. I do not invent a fact.",
            "She answered with something that was not in the Gospel, scripture, or what he had just taught.",
        );
        plant(
            3300,
            "open music studio surface not bright kit",
            "open music studio",
            "move into Music Studio; leave kit adjectives alone when the ask is to open the surface.",
            "restored from live citation of #441",
        );
        plant(
            4269,
            "No, Lena and Nico cannot both be…",
            "Lena says the jar is full. Nico says the jar is empty. Can both be right?",
            "No, Lena and Nico cannot both be right.",
            "I don't know this, and my reasoning layer isn't wired yet, so I won't invent it. What's the job, in one sentence?",
        );
        plant(
            4314,
            "chlorophyll produces the green colour of most…",
            "What produces the green colour of most plant leaves?",
            "chlorophyll produces the green colour of most plant leaves.",
            "I don't know this, and my reasoning layer isn't wired yet, so I won't invent it. What's the job, in one sentence?",
        );
        plant(
            4366,
            "the thinking canister id is khojj-syaaa-aaaao-a4uja-cai.",
            "What is the thinking canister id?",
            "the thinking canister id is khojj-syaaa-aaaao-a4uja-cai.",
            "From scripture #44, \"Gospel of Tia is compiled in from…\": Gospel of Tia is compiled in from backend/kip-wasm/gospel/tia.md.",
        );
        plant(
            4501,
            "Athens is the current capital of Greece.",
            "What is the current capital city of Greece?",
            "Athens is the current capital of Greece.",
            "From scripture #197, \"Brasilia.\": Brasilia.",
        );
    }

    #[test]
    fn weather_does_not_match_the_jar_puzzle() {
        plant_routing_fixtures();
        assert!(
            matching_scripture("what's the weather like in GJ Colorado right now?").is_none(),
            "weather must not hit #4269 on what's/right"
        );
    }

    #[test]
    fn favourite_colour_does_not_match_chlorophyll() {
        plant_routing_fixtures();
        let hit = matching_scripture("what's my favourite colour?");
        assert!(
            hit.as_ref().map(|a| a.id) != Some(4314),
            "colour ask must not hit #4314: {:?}",
            hit.map(|a| a.id)
        );
    }

    #[test]
    fn inspection_ask_does_not_match_thinking_canister() {
        plant_routing_fixtures();
        let hit = matching_scripture(
            "why do you think clients keep pushing the inspection date back",
        );
        assert!(
            hit.as_ref().map(|a| a.id) != Some(4366),
            "inspection ask must not hit #4366: {:?}",
            hit.map(|a| a.id)
        );
    }

    #[test]
    fn athens_matches_the_greece_capital_anchor() {
        plant_routing_fixtures();
        let hit = matching_scripture("Athens").expect("Athens should hit the capital anchor");
        assert_eq!(hit.id, 4501);
        assert!(hit.correction.contains("Athens"));
    }

    #[test]
    fn capital_of_greece_still_matches_the_planted_anchor() {
        plant_routing_fixtures();
        let hit = matching_scripture("what is the capital of Greece")
            .expect("capital of Greece should still hit #4501");
        assert_eq!(hit.id, 4501);
    }

    #[test]
    fn open_music_studio_still_matches_the_planted_pattern() {
        plant_routing_fixtures();
        let hit = matching_scripture("open music studio").expect("planted studio pattern");
        assert_eq!(hit.id, 3300);
    }

    #[test]
    fn yourself_asks_do_not_match_the_unknown_seed() {
        plant_routing_fixtures();
        assert!(matching_scripture("tell me about yourself").is_none());
        let hit = matching_scripture("tell me something about yourself");
        assert!(
            hit.as_ref().map(|a| a.id) != Some(10),
            "yourself ask must not hit #10: {:?}",
            hit.map(|a| a.id)
        );
    }

    #[test]
    fn day_ask_answers_from_the_pinned_canister_clock() {
        // terms() drops day/is/it, so this answer cannot come from the matcher.
        let draft = clock_draft("what day is it", "UTC").expect("day ask");
        assert_eq!(draft.source, "clock:day");
        assert!(draft.text.contains("Thursday, January 1, 1970"), "{}", draft.text);
        assert!(draft.text.contains("UTC"), "{}", draft.text);
        let kept = apply_scripture("what day is it", draft.clone());
        assert_eq!(kept.source, "clock:day");
        assert!(clock_draft("what is the capital of Greece", "UTC").is_none());
    }

    #[test]
    fn time_and_date_asks_use_the_clock_and_other_dates_do_not() {
        for q in [
            "can you tell me what day it is??",
            "whats today's date?",
            "what's the day today?",
        ] {
            let draft = clock_draft(q, "UTC").expect(q);
            assert_eq!(draft.source, "clock:day", "{q}");
            assert!(draft.text.contains("Thursday, January 1, 1970"), "{}", draft.text);
        }
        let timed = clock_draft("what is today's date and time?", "UTC").expect("date and time");
        assert_eq!(timed.source, "clock:day");
        assert!(timed.text.contains("12:00 AM"), "{}", timed.text);
        assert!(timed.text.contains("January 1, 1970"), "{}", timed.text);
        let year = clock_draft("what year is it", "UTC").expect("year");
        assert!(year.text.contains("1970"), "{}", year.text);
        for q in [
            "what is the date of the moon landing",
            "what day is the meeting",
            "what time is it in Tokyo",
        ] {
            assert!(clock_draft(q, "UTC").is_none(), "{q}");
        }
        let line = clock_line("UTC");
        assert!(line.contains("January 1, 1970"), "{line}");
        assert!(line.contains("only source"), "{line}");
    }

    #[test]
    fn a_knowledge_graph_answer_is_not_replaced_by_scripture() {
        // #48: apply_scripture used to override any non-gospel draft when a
        // question keyword matched an anchor. A graph answer stays.
        plant_routing_fixtures();
        plant(
            9850,
            "favourite colour is not a scripture quiz",
            "what's my favourite colour",
            "this planted teaching must not replace a stored colour.",
            "",
        );
        assert!(matching_scripture("what's my favourite colour").is_some());
        let kept = apply_scripture(
            "what's my favourite colour",
            Draft {
                text: "my favourite colour (thing):\n• is → blue\n\nThat's from what you've told me — I don't invent the rest. 💙".to_string(),
                source: "knowledge_graph:answered",
            },
        );
        assert_eq!(kept.source, "knowledge_graph:answered", "{}", kept.text);
        assert!(kept.text.to_lowercase().contains("blue"), "{}", kept.text);

        let asked = apply_scripture(
            "what is my favourite colour?",
            Draft {
                text: "my favourite colour (thing):\n• is → blue\n\nThat's from what you've told me — I don't invent the rest. 💙".to_string(),
                source: "knowledge_graph:answered",
            },
        );
        assert_eq!(asked.source, "knowledge_graph:answered", "{}", asked.text);
        assert!(asked.text.to_lowercase().contains("blue"), "{}", asked.text);

        // A miss can still be filled by a relevant teaching; an unrelated
        // chlorophyll quote must not answer the colour question.
        let miss = apply_scripture(
            "what's my favourite colour",
            Draft {
                text: "I don't have anything on my favourite colour yet.".to_string(),
                source: "knowledge_graph:miss",
            },
        );
        assert!(
            !miss.text.to_lowercase().contains("chlorophyll"),
            "{}",
            miss.text
        );
    }

}
