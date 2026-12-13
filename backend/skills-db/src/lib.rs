//! SKILLS_DB — Gospel versions and skill distribution
//! (ARCHITECTURE_FINAL §12.2; `wasm-and-kip.txt` "SKILLS_DB ACTOR").
//!
//! The design's daily check is bidirectional:
//!
//! ```text
//! KIP: "Any Gospel updates?"      SKILLS_DB: "Yes — v4.1 available"
//! KIP: downloads and loads it
//! KIP: uploads user-created skills
//! ```
//!
//! So this canister serves:
//! - the **Gospel version manifest** (`latest_gospel`), newest first, so a KIP
//!   can ask one question and get the answer without shipping the text twice;
//! - the **skill registry** (`latest_skills`, `get_skill`), one row per skill
//!   with its version and its definition text, so a KIP can pull what it does
//!   not have locally;
//! - **user-created skill uploads** (`upload_skill`), which any authenticated
//!   caller may submit — a user's own skill is theirs, and the admin can publish
//!   or reject it.
//!
//! Reads are open to authenticated callers (not the anonymous principal): a
//! client that has signed in may read the registry. Writes are split — the
//! Gospel manifest is admin-only, a skill upload is any signed-in caller, and
//! publishing is admin-only.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_cdk::{query, update};
use ic_cdk_macros::init;
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};
use serde::{Deserialize, Serialize};

type Memory = VirtualMemory<DefaultMemoryImpl>;

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct GospelVersion {
    pub version: String,
    pub wasm_hash: String,
    pub notes: String,
    pub at: u64,
    pub published_by: String,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct SkillVersion {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    /// "module" (compiled wasm), "definition" (SKILL.md text), "user".
    pub kind: String,
    /// The definition text, or a wasm hash for a compiled skill.
    pub source: String,
    pub requires: Vec<String>,
    pub author: String,
    pub at: u64,
    /// A user upload starts unpublished; the admin publishes it.
    pub published: bool,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Registry {
    pub gospel: Option<GospelVersion>,
    pub skills: Vec<String>,
    pub total: u64,
}

// ---------------------------------------------------------------------------
// Stable state
// ---------------------------------------------------------------------------

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    /// `g:<version>` -> GospelVersion (json)
    static GOSPEL: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))))
    );

    /// `s:<id>` -> SkillVersion (json) — the latest published version per id
    static SKILLS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))))
    );

    /// `u:<author>:<id>` -> SkillVersion (json) — user uploads awaiting publish
    static UPLOADS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))))
    );

    static META: RefCell<StableBTreeMap<Vec<u8>, u64, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))))
    );

    /// Admin: the writers the KIP uses for the manifest. A controller may always
    /// publish; this records the KIP so the daily sync can also land versions.
    static WRITER: RefCell<Option<Principal>> = RefCell::new(None);
}

fn now() -> u64 {
    ic_cdk::api::time()
}

fn admin() -> bool {
    let caller = ic_cdk::caller();
    ic_cdk::api::is_controller(&caller) || WRITER.with(|w| w.borrow().map_or(false, |k| k == caller))
}

fn authenticated() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in to read the skill registry.".to_string());
    }
    Ok(caller)
}

fn set_counter(key: &str, v: u64) {
    META.with(|m| m.borrow_mut().insert(key.as_bytes().to_vec(), v));
}

fn counter(key: &str) -> u64 {
    META.with(|m| m.borrow().get(&key.as_bytes().to_vec()).unwrap_or(0))
}

// ---------------------------------------------------------------------------
// Lifecycle
// ---------------------------------------------------------------------------

#[init]
fn init(writer: Option<Principal>) {
    let w = writer.unwrap_or(ic_cdk::caller());
    WRITER.with(|slot| *slot.borrow_mut() = Some(w));
}

#[update]
fn set_writer(keeper: Principal) -> Result<String, String> {
    if !ic_cdk::api::is_controller(&ic_cdk::caller()) {
        return Err("Only a controller can set the writer.".to_string());
    }
    WRITER.with(|slot| *slot.borrow_mut() = Some(keeper));
    Ok(format!("writer set to {keeper}"))
}

// ---------------------------------------------------------------------------
// Gospel manifest
// ---------------------------------------------------------------------------

/// Publish a Gospel version. Admin only: this is what a KIP would download and
/// become, so it is not a user-writable slot.
#[update]
fn publish_gospel(version: String, wasm_hash: String, notes: String) -> Result<GospelVersion, String> {
    if !admin() {
        return Err("Only an admin can publish a Gospel version.".to_string());
    }
    if version.trim().is_empty() {
        return Err("A Gospel version needs a version string.".to_string());
    }
    let entry = GospelVersion {
        version: version.clone(),
        wasm_hash,
        notes: notes.chars().take(2_000).collect(),
        at: now(),
        published_by: ic_cdk::caller().to_text(),
    };
    let json = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
    GOSPEL.with(|g| {
        g.borrow_mut()
            .insert(format!("g:{version}").into_bytes(), json.into_bytes())
    });
    set_counter("gospel_count", counter("gospel_count") + 1);
    Ok(entry)
}

/// The answer to "is there a new Gospel version?": the newest published one, and
/// its age, so the KIP can decide whether to download.
#[query]
fn latest_gospel() -> Result<Option<GospelVersion>, String> {
    authenticated()?;
    let newest = GOSPEL.with(|g| {
        g.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<GospelVersion>(&v).ok())
            .max_by_key(|e| e.at)
    });
    Ok(newest)
}

#[query]
fn gospel_versions() -> Result<Vec<GospelVersion>, String> {
    authenticated()?;
    let mut all: Vec<GospelVersion> = GOSPEL.with(|g| {
        g.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<GospelVersion>(&v).ok())
            .collect()
    });
    all.sort_by(|a, b| b.at.cmp(&a.at));
    Ok(all)
}

// ---------------------------------------------------------------------------
// Skill registry
// ---------------------------------------------------------------------------

/// Publish (or update) a skill in the registry. Used by the KIP's sync to push
/// the definitions it carries, and by the admin for compiled modules.
#[update]
fn register_skill(
    id: String,
    name: String,
    description: String,
    version: String,
    kind: String,
    source: String,
    requires: Vec<String>,
) -> Result<SkillVersion, String> {
    if !admin() {
        return Err("Only an admin or the KIP can register a skill.".to_string());
    }
    if id.trim().is_empty() {
        return Err("A skill needs an id.".to_string());
    }
    let entry = SkillVersion {
        id: id.clone(),
        name,
        description,
        version,
        kind,
        source,
        requires,
        author: ic_cdk::caller().to_text(),
        at: now(),
        published: true,
    };
    let json = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
    SKILLS.with(|s| {
        s.borrow_mut()
            .insert(format!("s:{id}").into_bytes(), json.into_bytes())
    });
    set_counter("skills_count", SKILLS.with(|s| s.borrow().len()));
    Ok(entry)
}

/// "Latest versions for download": every published skill, newest first. `since`
/// lets a KIP ask only for what changed after its last sync.
#[query]
fn latest_skills(since: Option<u64>) -> Result<Vec<SkillVersion>, String> {
    authenticated()?;
    let since = since.unwrap_or(0);
    let mut all: Vec<SkillVersion> = SKILLS.with(|s| {
        s.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<SkillVersion>(&v).ok())
            .filter(|s| s.at >= since)
            .collect()
    });
    all.sort_by(|a, b| b.at.cmp(&a.at));
    Ok(all)
}

#[query]
fn get_skill(id: String) -> Result<Option<SkillVersion>, String> {
    authenticated()?;
    Ok(SKILLS
        .with(|s| s.borrow().get(&format!("s:{id}").as_bytes().to_vec()))
        .and_then(|raw| serde_json::from_slice::<SkillVersion>(&raw).ok()))
}

/// The daily check's one call: what the registry holds, and the Gospel version.
#[query]
fn registry() -> Result<Registry, String> {
    authenticated()?;
    let gospel = latest_gospel().ok().flatten();
    let mut skills: Vec<String> = SKILLS.with(|s| {
        s.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<SkillVersion>(&v).ok())
            .map(|s| format!("{} v{}", s.id, s.version))
            .collect()
    });
    skills.sort();
    let total = skills.len() as u64;
    Ok(Registry {
        gospel,
        skills,
        total,
    })
}

// ---------------------------------------------------------------------------
// User-created skills
// ---------------------------------------------------------------------------

/// Any signed-in caller may submit their own skill. It lands unpublished: the
/// admin decides what enters the shared registry.
#[update]
fn upload_skill(
    id: String,
    name: String,
    description: String,
    version: String,
    source: String,
) -> Result<SkillVersion, String> {
    let caller = authenticated()?;
    if id.trim().is_empty() {
        return Err("A skill needs an id.".to_string());
    }
    if source.len() > 200_000 {
        return Err("That skill is over 200 KB — trim it before uploading.".to_string());
    }
    let entry = SkillVersion {
        id: id.clone(),
        name,
        description,
        version,
        kind: "user".to_string(),
        source,
        requires: vec![],
        author: caller.to_text(),
        at: now(),
        published: false,
    };
    let json = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
    UPLOADS.with(|u| {
        u.borrow_mut().insert(
            format!("u:{}:{id}", caller.to_text()).into_bytes(),
            json.into_bytes(),
        )
    });
    Ok(entry)
}

/// A caller's own uploads — the only place an unpublished skill is visible to its
/// author.
#[query]
fn my_uploads() -> Result<Vec<SkillVersion>, String> {
    let caller = authenticated()?;
    let prefix = format!("u:{}:", caller.to_text()).into_bytes();
    Ok(UPLOADS.with(|u| {
        u.borrow()
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .filter_map(|(_, v)| serde_json::from_slice::<SkillVersion>(&v).ok())
            .collect()
    }))
}

/// Admin: everything waiting for review, with the author attached.
#[query]
fn pending_uploads() -> Result<Vec<SkillVersion>, String> {
    if !admin() {
        return Err("Only an admin can review uploads.".to_string());
    }
    let mut all: Vec<SkillVersion> = UPLOADS.with(|u| {
        u.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<SkillVersion>(&v).ok())
            .collect()
    });
    all.sort_by(|a, b| b.at.cmp(&a.at));
    Ok(all)
}

/// Admin: promote an upload into the shared registry.
#[update]
fn publish_upload(author: String, id: String) -> Result<SkillVersion, String> {
    if !admin() {
        return Err("Only an admin can publish an upload.".to_string());
    }
    let key = format!("u:{author}:{id}");
    let raw = UPLOADS
        .with(|u| u.borrow().get(&key.as_bytes().to_vec()))
        .ok_or_else(|| "No such upload.".to_string())?;
    let mut entry: SkillVersion =
        serde_json::from_slice(&raw).map_err(|_| "That upload is unreadable.".to_string())?;
    entry.published = true;
    entry.at = now();
    let json = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
    SKILLS.with(|s| {
        s.borrow_mut()
            .insert(format!("s:{id}").into_bytes(), json.into_bytes())
    });
    UPLOADS.with(|u| {
        u.borrow_mut().remove(&key.as_bytes().to_vec());
    });
    Ok(entry)
}

#[query]
fn ping() -> String {
    format!(
        "SKILLS_DB — {} skill(s), {} Gospel version(s), writer: {:?}",
        SKILLS.with(|s| s.borrow().len()),
        GOSPEL.with(|g| g.borrow().len()),
        WRITER.with(|w| w.borrow().map(|p| p.to_text()))
    )
}
