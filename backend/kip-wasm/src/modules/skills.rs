//! Module 8 — `skills.rs`: the skill registry, the queue, and the daily check.
//!
//! Two kinds of skill live here, and the registry says which is which:
//!
//! - **Skill files** — the bundles in `skills/<name>/SKILL.md` (Tia's set:
//!   project context, communication modes, PM assistant, email triage, MEME tags,
//!   file structure, model choice). Each `SKILL.md` is compiled into the wasm at
//!   build time (`include_str!`), so the front matter gives the registry its name
//!   and description and the body is the instructions that skill runs on. This is
//!   the real definition the enable/toggle/queue paths were missing.
//! - **Module skills** — the capabilities the canister implements itself (gospel,
//!   scripture, knowledge graph, reminders, workstations, research, media, voice).
//!   They have no file; their "definition" is the module.
//!
//! Brent's own behaviour spec (`skills/zo-behavior-web/`) is deliberately *not*
//! registered: it is his spec, not Tia's. Her voice comes from the Gospel files.
//!
//! Distribution is still missing: SKILLS_DB would ship compiled wasm and daily
//! versions (§12.2), and no skill has been compiled to wasm yet. `daily_check`
//! says exactly that rather than pretending a sync happened.
//!
//! Recovered: `load_workstation_wasm`, `check_for_updates`, `register_skill`
//! (`docs/recovered/2025-claude-export/rust/skills/`). Those fragments are
//! signatures without bodies, so the store, the registry and the routing table
//! are rebuilt from the spec.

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
    /// The one-line description from the skill's front matter.
    pub description: String,
    pub version: String,
    /// `defined` (definition loaded, wasm not compiled) | `module` (implemented
    /// in the canister) | `queued` (waiting for SKILLS_DB) | `missing`
    pub status: String,
    /// `skill-file` | `module`
    pub source: String,
    /// Words that route a request here.
    pub cues: Vec<String>,
    /// Extra capability this skill needs, if any.
    pub requires: Option<String>,
    /// Characters of instructions the definition carries (0 for module skills).
    pub instructions_chars: u32,
    pub registered_at: u64,
}

fn key(id: &str) -> String {
    format!("skill:{id}")
}

// ---------------------------------------------------------------------------
// Definitions compiled in from skills/<name>/SKILL.md
// ---------------------------------------------------------------------------

/// (folder id, SKILL.md contents, routing cues)
const DEFINED: &[(&str, &str, &[&str])] = &[
    (
        "tia-project-context",
        include_str!("../../../../skills/tia-project-context/SKILL.md"),
        &["tia project", "kip", "anthropic", "architecture", "canister", "wasm"],
    ),
    (
        "communication-modes",
        include_str!("../../../../skills/communication-modes/SKILL.md"),
        &["voice mode", "tone", "writing mode", "tts", "speak"],
    ),
    (
        "pm-assistant-for-ai",
        include_str!("../../../../skills/pm-assistant-for-ai/SKILL.md"),
        &["meeting notes", "action items", "stakeholders", "status update", "issue"],
    ),
    (
        "email-reader-triage",
        include_str!("../../../../skills/email-reader-triage/SKILL.md"),
        &["email", "inbox", "gmail", "triage", "thread"],
    ),
    (
        "meme-tag-system-web",
        include_str!("../../../../skills/meme-tag-system-web/SKILL.md"),
        &["meme", "tag", "breakthrough", "capture"],
    ),
    (
        "file-structure-reference",
        include_str!("../../../../skills/file-structure-reference/SKILL.md"),
        &["file structure", "where do my files", "folder", "meme file"],
    ),
    (
        "opus-vs-sonnet-compression-levels",
        include_str!("../../../../skills/opus-vs-sonnet-compression-levels/SKILL.md"),
        &["model choice", "opus", "sonnet", "compression"],
    ),
];

/// The module-backed capabilities: implemented in the canister, no file.
const MODULE_SKILLS: &[(&str, &str, &[&str], Option<&str>)] = &[
    ("gospel", "Gospel voice", &["gospel", "who are you", "your values"], None),
    ("scripture", "Scripture anchors", &["anchor", "scripture", "correct me"], None),
    (
        "knowledge_graph",
        "Knowledge graph",
        &["remember", "who is", "what is", "my brother", "my company"],
        None,
    ),
    ("reminders", "Reminders", &["remind", "reminder", "schedule", "calendar"], None),
    ("workstations", "Workstations", &["open", "launch", "browser", "vst"], None),
    ("research", "Web research", &["search for", "look up", "research", "find out"], None),
    (
        "media",
        "Image and video",
        &["image", "video", "render", "generate a picture"],
        Some("image_generation"),
    ),
    ("voice", "Voice", &["say it out loud", "read that to me", "voice"], Some("voice_output")),
];

/// The body of a `SKILL.md`: everything after the closing front-matter fence.
fn body_of(markdown: &str) -> &str {
    let mut lines = markdown.lines();
    if lines.next().map(|l| l.trim()) != Some("---") {
        return markdown;
    }
    for (i, line) in markdown.lines().enumerate().skip(1) {
        if line.trim() == "---" {
            let start = markdown
                .lines()
                .take(i + 1)
                .map(|l| l.len() + 1)
                .sum::<usize>()
                .min(markdown.len());
            return &markdown[start..];
        }
    }
    markdown
}

/// `name:` from the front matter, falling back to the folder id.
fn name_of(markdown: &str, fallback: &str) -> String {
    for line in markdown.lines().take(12) {
        if let Some(rest) = line.strip_prefix("name:") {
            let v = rest.trim().trim_matches('"').trim();
            if !v.is_empty() {
                return v.to_string();
            }
        }
    }
    fallback.to_string()
}

/// `description:` from the front matter.
fn description_of(markdown: &str) -> String {
    for line in markdown.lines().take(12) {
        if let Some(rest) = line.strip_prefix("description:") {
            return rest.trim().trim_matches('"').trim().to_string();
        }
    }
    String::new()
}

/// The instructions a skill runs on, for the registry and for prompt assembly.
pub fn instructions(id: &str) -> Option<String> {
    DEFINED
        .iter()
        .find(|(folder, _, _)| *folder == id)
        .map(|(_, text, _)| body_of(text).to_string())
}

fn seed_definitions() -> Vec<Skill> {
    let mut out = Vec::new();
    for (id, text, cues) in DEFINED {
        out.push(Skill {
            id: id.to_string(),
            name: name_of(text, id),
            description: description_of(text),
            version: "1.0".to_string(),
            status: "defined".to_string(),
            source: "skill-file".to_string(),
            cues: cues.iter().map(|c| c.to_string()).collect(),
            requires: None,
            instructions_chars: body_of(text).chars().count() as u32,
            registered_at: 0,
        });
    }
    for (id, name, cues, requires) in MODULE_SKILLS {
        out.push(Skill {
            id: id.to_string(),
            name: name.to_string(),
            description: "Implemented in this canister.".to_string(),
            version: "1.0".to_string(),
            status: "module".to_string(),
            source: "module".to_string(),
            cues: cues.iter().map(|c| c.to_string()).collect(),
            requires: requires.map(|s| s.to_string()),
            instructions_chars: 0,
            registered_at: 0,
        });
    }
    out
}

fn save(skill: &Skill) -> Result<(), String> {
    let json = serde_json::to_string(skill).map_err(|e| format!("Encode error: {e}"))?;
    with(|m| store::put(m, &key(&skill.id), &json));
    Ok(())
}

fn seed_if_empty() {
    if with(|m| store::count(m, "skill:")) == 0 {
        for mut skill in seed_definitions() {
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

/// Re-seed the registry from the definitions. Idempotent, and bumping `SEED`
/// re-registers after a definition changes without touching a user's enable list.
const SEED: &str = "2";

pub fn migrate() {
    if crate::state_get("skills:seed").as_deref() == Some(SEED) {
        return;
    }
    for mut skill in seed_definitions() {
        skill.registered_at = crate::get_current_time();
        let _ = save(&skill);
    }
    crate::state_put("skills:seed", SEED);
}

/// How many skills came from a file, and how many are module-backed.
pub fn counts() -> (usize, usize) {
    let all = registry();
    (
        all.iter().filter(|s| s.source == "skill-file").count(),
        all.iter().filter(|s| s.source == "module").count(),
    )
}

/// Skill ids enabled for a caller, from their user record. The registry and the
/// user's settings are the same list — there is no second source of truth.
pub fn enabled(caller: &Principal) -> Vec<String> {
    crate::load_user(*caller)
        .map(|u| u.skills_enabled)
        .unwrap_or_default()
}

pub fn is_enabled(caller: &Principal, skill: &str) -> bool {
    enabled(caller).iter().any(|s| s == skill)
}

/// Turn a skill on for the caller (writes the user record).
pub fn enable(caller: &Principal, id: &str) -> Result<Vec<String>, String> {
    let skill = get(id).ok_or_else(|| format!("I don't have a skill called {id}."))?;
    if let Some(cap) = &skill.requires {
        let caps = crate::load_user(*caller)
            .map(|u| {
                let c = u.capabilities;
                let mut v = Vec::new();
                if c.image_generation {
                    v.push("image_generation");
                }
                if c.voice_output {
                    v.push("voice_output");
                }
                if c.premium_voice {
                    v.push("premium_voice");
                }
                if c.video_generation {
                    v.push("video_generation");
                }
                v
            })
            .unwrap_or_default();
        if !caps.iter().any(|c| c == cap) {
            return Err(format!(
                "{} needs the {} capability — turn it on in Settings and I'll enable it.",
                skill.name,
                cap.replace('_', " ")
            ));
        }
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
        description: String::new(),
        version: if version.trim().is_empty() { "1.0".to_string() } else { version.trim().to_string() },
        status: "queued".to_string(),
        source: "module".to_string(),
        cues,
        requires,
        instructions_chars: 0,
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

/// The design's daily check: SKILLS_DB says which versions to hold. The answer
/// is cached in STATE by `sync_from_skills_db`; this reads the cache so the query
/// endpoint stays a query.
pub fn daily_check() -> String {
    let (files, modules) = counts();
    let queued = pending();
    let mut out = format!(
        "{files} skill definition(s) loaded from skills/, {modules} implemented in the canister."
    );
    // The last sync's answer, when one has run: SKILLS_DB is deployed and the
    // KIP has already asked it (see `skills_sync` in lib.rs).
    if let Some(checked) = crate::state_get("skills_db_check") {
        out.push(' ');
        out.push_str(&checked);
        return out;
    }
    if queued.is_empty() {
        out.push_str(&format!(
            " {SKILLS_DB_SEAM} has not been checked yet — no compiled skill wasm is distributed, and nothing is queued."
        ));
    } else {
        out.push_str(&format!(
            " {SKILLS_DB_SEAM} has not been checked yet — {} update(s) queued locally: {}.",
            queued.len(),
            queued
                .iter()
                .map(|(id, v)| format!("{id} v{v}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    out
}

/// What `skills_sync` will push up: one row per skill the KIP carries, in the
/// shape SKILLS_DB stores.
pub fn downloadable() -> Vec<(String, String, String, String, String, Vec<String>, String)> {
    registry()
        .into_iter()
        .map(|s| {
            let kind = if s.source == "module" { "module" } else { "definition" };
            let body = instructions(&s.id).unwrap_or_default();
            (
                s.id.clone(),
                s.name.clone(),
                s.description.clone(),
                s.version.clone(),
                kind.to_string(),
                s.requires.clone().map(|r| vec![r]).unwrap_or_default(),
                body,
            )
        })
        .collect()
}

/// The skill intent: list, or turn one on/off.
pub fn handle(ctx: &RequestContext, route: &Route, _text: &str) -> Draft {
    let wanted = route.params.skill.clone().unwrap_or_default();
    if wanted.is_empty() {
        let list = registry();
        let on = enabled(&ctx.caller);
        let mut out = String::from("Skills I can run:\n");
        for s in list.iter().take(16) {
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
    fn every_defined_skill_parses_its_front_matter() {
        let skills = seed_definitions();
        assert_eq!(skills.iter().filter(|s| s.source == "skill-file").count(), DEFINED.len());
        let ctx = skills.iter().find(|s| s.id == "tia-project-context").unwrap();
        assert!(!ctx.description.is_empty(), "front matter description is missing");
        assert!(ctx.instructions_chars > 500, "body did not parse");
    }

    #[test]
    fn zo_behavior_is_not_tia_skill() {
        assert!(seed_definitions().iter().all(|s| s.id != "zo-behavior-web"));
    }

    #[test]
    fn module_skills_declare_their_capabilities() {
        let media = seed_definitions().into_iter().find(|s| s.id == "media").unwrap();
        assert_eq!(media.requires.as_deref(), Some("image_generation"));
        assert_eq!(media.status, "module");
    }

    #[test]
    fn body_starts_after_the_front_matter() {
        let md = "---\nname: x\ndescription: y\n---\n\n# Body\ntext";
        assert!(body_of(md).trim_start().starts_with("# Body"));
    }
}
