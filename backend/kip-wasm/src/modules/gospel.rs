//! Module 4 — `gospel.rs`: Tia's voice, the frozen rules, and scripture.
//!
//! Three jobs, all of them the same job from different angles:
//!
//! 1. **Voice** — the words. Every greeting, acknowledgement and fallback comes
//!    from the phrase tables here (drawn from `docs/NL_PATTERN_LIBRARY.md`, which
//!    is the recovered natural-language library), varied by `pick` so she never
//!    sounds canned.
//! 2. **Frozen rules** — the fourteen Gospel anchors are compiled in and
//!    immutable; only an admin can append to the Gospel, and only by promoting
//!    scripture (`promote`), which bumps the version every reply is traced to.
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
pub const VERSION: &str = "5.0";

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
        .filter(|a| a.status == "scripture")
        .collect();
    anchors.sort_by_key(|a| a.id);
    anchors.iter().map(format_anchor).collect::<Vec<_>>().join("\n---\n\n")
}

pub fn add_anchor(fields: AnchorFields) -> Result<u64, String> {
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

/// Promote scripture into the frozen Gospel. Admin only; appends in place and
/// bumps the version. Never promotes an anchor already frozen.
pub fn promote(id: u64, is_admin: bool) -> Result<Anchor, String> {
    if !is_admin {
        return Err(format!(
            "Anchor #{id} stays scripture until you promote it — that gate is yours, not mine."
        ));
    }
    let mut anchor = load_anchor(id).ok_or_else(|| format!("I don't have an anchor #{id}."))?;
    if anchor.status == "gospel" {
        return Err(format!("#{id} is already Gospel."));
    }
    let updated = format!(
        "{}\n\n{}\n",
        crate::state_get("gospel").unwrap_or_default(),
        format_anchor(&anchor)
    );
    crate::state_put("gospel", &updated);
    crate::state_put("gospel_version", &crate::get_current_time().to_string());

    anchor.status = "gospel".to_string();
    anchor.promoted_at = Some(crate::get_current_time());
    anchor.validated_by = Some(ic_cdk::caller());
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
        created_at: crate::get_current_time(),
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

/// Auto-anchor a correction in the flow of conversation and say so.
pub fn auto_anchor(author: &Principal, user_text: &str, correction: &str) -> Draft {
    match write_scripture(author, user_text, correction) {
        Some((id, true)) => Draft {
            text: format!(
                "#{id} is already in scripture with that rule — I haven't written a second copy. \"promote #{id}\" when it's proven. 💙"
            ),
            source: "gospel:scripture_duplicate",
        },
        Some((id, false)) => Draft {
            text: pick(&[
                "Anchored as scripture #{id} — \"{title}\".\n\nLive now, editable until you promote it. \"promote #{id}\" when it's proven, and it freezes into the Gospel. 💙",
                "Written down: scripture #{id}, \"{title}\". It's mine to keep and yours to promote — say \"promote #{id}\" when it proves out. 💙",
                "#{id} is in scripture — \"{title}\". I'll hold it there until you decide it's true enough to freeze. 💙",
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

/// Split the Gospel into its numbered sections so an answer can quote the part
/// that matters instead of dumping the cover page. A section break is a line of
/// only ═ or ─ characters; short fragments are folded into the previous section.
pub fn sections() -> Vec<String> {
    let gospel = crate::state_get("gospel").unwrap_or_default();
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

pub fn best_section(query: &str) -> Option<String> {
    let q: Vec<&str> = query
        .split_whitespace()
        .filter(|w| w.chars().count() > 3)
        .collect();
    let mut best: Option<(usize, String)> = None;
    for section in sections() {
        let lower = section.to_lowercase();
        let score = q.iter().filter(|w| lower.contains(&w.to_lowercase())).count();
        if score > 0 && best.as_ref().map_or(true, |(b, _)| score > *b) {
            best = Some((score, section));
        }
    }
    best.map(|(_, section)| section.chars().take(900).collect())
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
}

// ---------------------------------------------------------------------------
// Answering
// ---------------------------------------------------------------------------

/// A reply before Safety_OS has looked at it.
pub struct Draft {
    pub text: String,
    /// Where the words came from, for the trace and for later analytics.
    pub source: &'static str,
}

pub fn anchor_format_answer() -> String {
    "Here's the shape, the one the Gospel shows by example:\n\n\
**NR2 #12: Short title that names the behaviour**\n\
Pattern: what actually happened — the friction, in the moment.\n\
Correction: what should have happened instead, and why.\n\
Result: the outcome, and when to reach for it again.\n\
Real-World Example: the specific instance it came from.\n\n\
Tier is NR1 (core), NR2 (working rule) or PROFESSIONAL. An anchor starts as scripture — editable, mine to suggest, yours to approve. When you promote it, it appends to the Gospel and freezes. I never promote my own.\n\n\
Talk to me and I'll write them as we go: correct me mid-sentence and I'll turn it into an anchor. 💙"
        .to_string()
}

fn help_answer() -> String {
    "Right now I answer from the Gospel and from my scripture, and I write new scripture as we talk:\n\n1. Correct me — \"no, keep it to two sentences\" — and I anchor it.\n2. Say \"show scripture\" to see what I've learned.\n3. Say \"promote #N\" when one has proven out, and it becomes Gospel.\n4. Tell me a fact about your world — \"my brother is Dave\" — and I keep it.\n\nWhat's the job? 💙"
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

/// Voice intents: everything that does not belong to another module's store.
pub fn respond(ctx: &RequestContext, route: &Route, _bundle: &ContextBundle, text: &str) -> Draft {
    if ctx.locked_out {
        return Draft {
            text: "Your account is paused right now, so I'm holding off on new work. Once it's lifted I'll pick up where we left off. 💙".to_string(),
            source: "gospel:locked_out",
        };
    }

    let t = text.trim().to_lowercase();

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
            text: pick(voice::IDENTITY).to_string(),
            source: "gospel:identity",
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
            if let Some(section) = best_section(&t) {
                Draft {
                    text: format!("Here's the part of the Gospel that covers that:\n\n{section}"),
                    source: "gospel:section",
                }
            } else {
                let gospel = crate::state_get("gospel").unwrap_or_default();
                let head: String = gospel.chars().take(600).collect();
                Draft {
                    text: format!("From the Gospel, version {}:\n\n{}", version(), head),
                    source: "gospel:head",
                }
            }
        }
        // The 5%: flagged for the model, answered honestly by the rule layer
        // until the chj4z path is wired.
        Intent::Open => Draft {
            text: pick(voice::MODEL_PENDING).to_string(),
            source: match route.strategy {
                Strategy::Model => "gospel:model_pending",
                Strategy::RuleLayer => "gospel:fallback",
            },
        },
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
                    Ok(_) => Draft {
                        text: format!(
                            "#{id} is Gospel now — frozen, and it applies to everything I do from here. 💙"
                        ),
                        source: "gospel:promoted",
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
            out.push_str("\nSay \"show scripture\" for the full text, or \"promote #N\" to move one into the Gospel.");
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
            let pattern = super::memories::last_user_text(&ctx.caller);
            auto_anchor(&ctx.caller, &pattern, text)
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
}
