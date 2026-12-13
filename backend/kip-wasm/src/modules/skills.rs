//! Module 8 — `skills.rs`: the skill registry, the queue, and the daily check.
//!
//! Skills are wasm modules distributed by SKILLS_DB and queued for load. That
//! canister is not deployed yet, so this module does the two halves it can do
//! honestly:
//!
//! - **The registry** — every skill the canister can run, with its version, its
//!   cues (so a message can be routed to it), and whether it needs a load. It
//!   lives in stable memory, so a skill registered at runtime survives upgrades.
//! - **The queue and the check** — `queue_load` records what SKILLS_DB would be
//!   asked for, `daily_check` reports exactly what is missing instead of
//!   pretending a sync happened (`SKILLS_DB_SEAM`).
//!
//! Recovered: `load_workstation_wasm`, `check_for_updates`, `register_skill`
//! (`docs/recovered/2025-claude-export/rust/skills/`). Those fragments are
//! signatures without bodies, so the store and the routing table are rebuilt
//! from the spec's skill list; the enable/disable half reuses the live user
//! record's `skills_enabled` so settings and this module never disagree.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_stable_structures::StableBTreeMap;
use serde::{Deserialize as SerdeDeserialize, Serialize};

use super::gospel::Draft;
use super::manager::RequestContext;
use super::orchestrator::Route;
use super::store::{self, Mem};

/// The design's distribution canister (§12.2). Not deployed.
pub const SKILLS_DB_SEAM: &str = "SKILLS_DB";

thread_local! {
    static SK: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(7));
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    SK.with(|m| f(&mut m.borrow_mut()))
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub version: String,
    /// `loaded` | `queued` | `missing`
    pub status: String,
    /// Words that route a request here.
    pub cues: Vec<String>,
    /// Extra capability this skill needs, if any.
    pub requires: Option<String>,
    pub registered_at: u64,
}

fn key(id: &str) -> String {
    format!("skill:{id}")
}

/// The skill set the canister can run without SKILLS_DB: the gospel/scripture
/// layer plus the beats of the workstation line. Seeded once.
fn seed() -> Vec<Skill> {
    let mut out = Vec::new();
    let mut add = |id: &str, name: &str, cues: &[&str], requires: Option<&str>| {
        out.push(Skill {
            id: id.to_string(),
            name: name.to_string(),
            version: "1.0".to_string(),
            status: "loaded".to_string(),
            cues: cues.iter().map(|c| c.to_string()).collect(),
            requires: requires.map(|s| s.to_string()),
            registered_at: 0,
        });
    };
    add("gospel", "Gospel voice", &["gospel", "who are you", "your values"], None);
    add("scripture", "Scripture anchors", &["anchor", "scripture", "correct me"], None);
    add(
        "knowledge_graph",
        "Knowledge graph",
        &["remember", "who is", "what is", "my brother", "my company"],
        None,
    );
    add(
        "reminders",
        "Reminders",
        &["remind", "reminder", "schedule", "calendar"],
        None,
    );
    add("workstations", "Workstations", &["open", "launch", "browser", "vst"], None);
    add(
        "research",
        "Web research",
        &["search for", "look up", "research", "find out"],
        None,
    );
    add(
        "media",
        "Image and video",
        &["image", "video", "render", "generate a picture"],
        Some("image_generation"),
    );
    add("voice", "Voice", &["say it out loud", "read that to me", "voice"], Some("voice_output"));
    out
}

fn save(skill: &Skill) -> Result<(), String> {
    let json = serde_json::to_string(skill).map_err(|e| format!("Encode error: {e}"))?;
    with(|m| store::put(m, &key(&skill.id), &json));
    Ok(())
}

fn seed_if_empty() {
    if with(|m| store::count(m, "skill:")) == 0 {
        for mut skill in seed() {
            skill.registered_at = crate::get_current_time();
            let _ = save(&skill);
        }
    }
}

pub fn registry() -> Vec<Skill> {
    seed_if_empty();
    let mut out: Vec<Skill> = with(|m| store::scan(m, "skill:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Skill>(&v).ok())
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

pub fn get(id: &str) -> Option<Skill> {
    with(|m| store::get(m, &key(id))).and_then(|j| serde_json::from_str(&j).ok())
}

/// Skill ids enabled for a caller, from their user record. The registry and the
/// user's settings are the same list — there is no second source of truth.
pub fn enabled(caller: &Principal) -> Vec<String> {
    crate::get_enabled_skills(*caller).unwrap_or_default()
}

pub fn is_enabled(caller: &Principal, skill: &str) -> bool {
    enabled(caller).iter().any(|s| s == skill)
}

/// Turn a skill on for the caller (writes the user record).
pub fn enable(caller: &Principal, id: &str) -> Result<Vec<String>, String> {
    if get(id).is_none() {
        return Err(format!("I don't have a skill called {id}."));
    }
    let mut list = enabled(caller);
    if !list.iter().any(|s| s == id) {
        list.push(id.to_string());
    }
    crate::set_enabled_skills(*caller, list.clone())?;
    Ok(list)
}

pub fn disable(caller: &Principal, id: &str) -> Result<Vec<String>, String> {
    let mut list = enabled(caller);
    list.retain(|s| s != id);
    crate::set_enabled_skills(*caller, list.clone())?;
    Ok(list)
}

/// Which skill a message belongs to: the longest cue that matches wins, so
/// "image" does not beat "create an image" for the media skill.
pub fn route(text: &str) -> Option<Skill> {
    let t = text.to_lowercase();
    let mut best: Option<(usize, Skill)> = None;
    for skill in registry() {
        for cue in &skill.cues {
            if t.contains(cue.as_str()) {
                let score = cue.len();
                if best.as_ref().map_or(true, |(s, _)| score > *s) {
                    best = Some((score, skill.clone()));
                }
            }
        }
    }
    best.map(|(_, s)| s)
}

/// Register or update a skill (admin, or the SKILLS_DB sync when it exists).
pub fn register(
    id: &str,
    name: &str,
    version: &str,
    cues: Vec<String>,
    requires: Option<String>,
    is_admin: bool,
) -> Result<Skill, String> {
    if !is_admin {
        return Err("Registering a skill is an admin write".to_string());
    }
    if super::knowledge_graph::slug(id).is_empty() {
        return Err("A skill needs an id".to_string());
    }
    let skill = Skill {
        id: super::knowledge_graph::slug(id),
        name: if name.trim().is_empty() { id.to_string() } else { name.trim().to_string() },
        version: if version.trim().is_empty() { "1.0".to_string() } else { version.trim().to_string() },
        status: "queued".to_string(),
        cues,
        requires,
        registered_at: crate::get_current_time(),
    };
    save(&skill)?;
    with(|m| store::put(m, &format!("queue:{}", skill.id), &skill.version));
    Ok(skill)
}

/// What SKILLS_DB would be asked for on the next sync.
pub fn pending() -> Vec<(String, String)> {
    with(|m| store::scan(m, "queue:"))
        .into_iter()
        .map(|(k, v)| (k.trim_start_matches("queue:").to_string(), v))
        .collect()
}

/// The design's daily check: SKILLS_DB says which versions to hold. Until that
/// canister exists this is honest about it rather than silently doing nothing.
pub fn daily_check() -> String {
    let queued = pending();
    if queued.is_empty() {
        format!(
            "{SKILLS_DB_SEAM} is not deployed — running the {} skills compiled into this canister, nothing queued.",
            registry().len()
        )
    } else {
        format!(
            "{SKILLS_DB_SEAM} is not deployed — {} skill update(s) are queued locally: {}.",
            queued.len(),
            queued
                .iter()
                .map(|(id, v)| format!("{id} v{v}"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// The skill intent: list, or turn one on/off.
pub fn handle(ctx: &RequestContext, route: &Route, _text: &str) -> Draft {
    let wanted = route.params.skill.clone().unwrap_or_default();
    if wanted.is_empty() {
        let list = registry();
        let on = enabled(&ctx.caller);
        let mut out = String::from("Skills I can run:\n");
        for s in list.iter().take(12) {
            let mark = if on.iter().any(|x| x == &s.id) { "on" } else { "available" };
            out.push_str(&format!("• {} — {} ({})\n", s.name, s.id, mark));
        }
        out.push_str(&format!("\n{}", daily_check()));
        return Draft {
            text: out,
            source: "skills:listed",
        };
    }
    let id = super::knowledge_graph::slug(&wanted);
    match get(&id) {
        Some(skill) => match enable(&ctx.caller, &id) {
            Ok(_) => Draft {
                text: format!("{} is on. 💙", skill.name),
                source: "skills:enabled",
            },
            Err(e) => Draft {
                text: format!("I couldn't turn that on: {e}"),
                source: "skills:enable_failed",
            },
        },
        None => Draft {
            text: format!(
                "I don't have a skill called {wanted}. Try: {}.",
                registry().iter().take(6).map(|s| s.id.clone()).collect::<Vec<_>>().join(", ")
            ),
            source: "skills:unknown",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_covers_the_documented_skills() {
        let ids: Vec<String> = seed().into_iter().map(|s| s.id).collect();
        for expected in ["gospel", "scripture", "knowledge_graph", "reminders", "workstations"] {
            assert!(ids.contains(&expected.to_string()), "missing {expected}");
        }
    }

    #[test]
    fn media_skill_declares_its_capability() {
        let media = seed().into_iter().find(|s| s.id == "media").unwrap();
        assert_eq!(media.requires.as_deref(), Some("image_generation"));
    }
}
