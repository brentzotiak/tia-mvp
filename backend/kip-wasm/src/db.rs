//! `db.rs` — the three storage canisters' client: USER_DB, ADMIN_DB, SKILLS_DB.
//!
//! The design (§12.2, `wasm-and-kip.txt`) puts three canisters beside the KIP:
//! conversations outside the hot path, the audit trail, and Gospel/skill
//! distribution. Until this module existed the seams in `memories.rs`,
//! `safety.rs` and `skills.rs` refused by name — which was honest but left the
//! data in the KIP. They now call these functions, and every refusal path stays:
//! if a canister id is unset or the call fails, the caller gets the seam's own
//! message and nothing is dropped.
//!
//! Canister ids live in the KIP's STATE so they can be re-pointed with
//! `set_db_ids` without a rebuild. The compiled defaults are the canisters
//! deployed on 2026-12-13.

use candid::{CandidType, Principal};
use serde::{Deserialize, Serialize};

use crate::modules::safety::{ExportBatch, FlagRecord};

// The canisters deployed 2026-12-13.
pub const USER_DB_DEFAULT: &str = "ysqpn-raaaa-aaaao-bbxva-cai";
pub const ADMIN_DB_DEFAULT: &str = "yvrjz-4yaaa-aaaao-bbxvq-cai";
pub const SKILLS_DB_DEFAULT: &str = "yawyu-5qaaa-aaaao-bbxwa-cai";

fn resolve(key: &str, default: &str) -> Option<Principal> {
    crate::state_get(key)
        .and_then(|t| Principal::from_text(t.trim()).ok())
        .or_else(|| Principal::from_text(default).ok())
}

pub fn user_db() -> Option<Principal> {
    resolve("user_db", USER_DB_DEFAULT)
}

pub fn admin_db() -> Option<Principal> {
    resolve("admin_db", ADMIN_DB_DEFAULT)
}

pub fn skills_db() -> Option<Principal> {
    resolve("skills_db", SKILLS_DB_DEFAULT)
}

// ---------------------------------------------------------------------------
// USER_DB wire types (mirror `backend/user-db`)
// ---------------------------------------------------------------------------

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ArchivedTurn {
    pub role: String,
    pub text: String,
    pub at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct UserBatch {
    pub principal: String,
    pub turns: Vec<ArchivedTurn>,
    pub digest: Vec<String>,
    pub generated_at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct UserTurnPage {
    pub principal: String,
    pub turns: Vec<ArchivedTurn>,
    pub total: u64,
    pub next_before: Option<u64>,
}

// ---------------------------------------------------------------------------
// SKILLS_DB wire types (mirror `backend/skills-db`)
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
    pub kind: String,
    pub source: String,
    pub requires: Vec<String>,
    pub author: String,
    pub at: u64,
    pub published: bool,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Registry {
    pub gospel: Option<GospelVersion>,
    pub skills: Vec<String>,
    pub total: u64,
}

// ---------------------------------------------------------------------------
// Calls
//
// Each takes the target principal so a test can pass a local one; `None` from
// the resolver is answered by the caller with its own seam refusal.
// ---------------------------------------------------------------------------

use ic_cdk::api::call::call;

/// Push a batch of old turns to USER_DB. Answers how many rows landed.
pub async fn archive(to: Principal, batch: UserBatch) -> Result<u64, String> {
    match call::<_, (Result<u64, String>,)>(to, "archive_batch", (batch,)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("USER_DB call failed ({code:?}): {message}")),
    }
}

/// Read a user's archived turns back — the "what did we discuss last week"
/// path. Newest first.
pub async fn turns(
    to: Principal,
    principal: String,
    before: Option<u64>,
    limit: u64,
) -> Result<UserTurnPage, String> {
    match call::<_, (Result<UserTurnPage, String>,)>(to, "get_turns", (principal, before, limit)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("USER_DB call failed ({code:?}): {message}")),
    }
}

pub async fn search(
    to: Principal,
    principal: String,
    needle: String,
) -> Result<UserTurnPage, String> {
    match call::<_, (Result<UserTurnPage, String>,)>(to, "search_turns", (principal, needle, 2_000u64)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("USER_DB call failed ({code:?}): {message}")),
    }
}

/// Push the knowledge-graph backup blob.
pub async fn kg_backup(to: Principal, blob: Vec<u8>, nodes: u64, edges: u64) -> Result<u64, String> {
    match call::<_, (Result<u64, String>,)>(to, "put_kg_backup", (blob, nodes, edges)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("USER_DB call failed ({code:?}): {message}")),
    }
}

/// The KIP's `safety_flush()`: the flag outbox goes to ADMIN_DB.
pub async fn export_flags(to: Principal, batch: ExportBatch) -> Result<u64, String> {
    match call::<_, (Result<u64, String>,)>(to, "export_violation_from_kip", (batch,)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("ADMIN_DB call failed ({code:?}): {message}")),
    }
}

pub async fn log_activity(
    to: Principal,
    entries: Vec<ActivityEntry>,
) -> Result<u64, String> {
    match call::<_, (Result<u64, String>,)>(to, "log_activity", (entries,)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("ADMIN_DB call failed ({code:?}): {message}")),
    }
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ActivityEntry {
    pub at: u64,
    pub kind: String,
    pub principal: String,
    pub detail: String,
}

/// The daily check's question: "any Gospel updates, and what skills do you hold?"
pub async fn registry(to: Principal) -> Result<Registry, String> {
    match call::<_, (Result<Registry, String>,)>(to, "registry", ()).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("SKILLS_DB call failed ({code:?}): {message}")),
    }
}

/// Push one skill definition up, so SKILLS_DB can serve it to any KIP.
pub async fn register_skill(to: Principal, skill: SkillVersion) -> Result<(), String> {
    let args = (
        skill.id,
        skill.name,
        skill.description,
        skill.version,
        skill.kind,
        skill.source,
        skill.requires,
    );
    match call::<_, (Result<SkillVersion, String>,)>(to, "register_skill", args).await {
        Ok((Ok(_),)) => Ok(()),
        Ok((Err(e),)) => Err(e),
        Err((code, message)) => Err(format!("SKILLS_DB call failed ({code:?}): {message}")),
    }
}

/// Publish the Gospel version the KIP is running.
pub async fn publish_gospel(
    to: Principal,
    version: String,
    wasm_hash: String,
    notes: String,
) -> Result<(), String> {
    match call::<_, (Result<GospelVersion, String>,)>(to, "publish_gospel", (version, wasm_hash, notes)).await {
        Ok((Ok(_),)) => Ok(()),
        Ok((Err(e),)) => Err(e),
        Err((code, message)) => Err(format!("SKILLS_DB call failed ({code:?}): {message}")),
    }
}

/// One flag row, for the admin view straight from ADMIN_DB.
pub async fn flags(to: Principal, limit: u64) -> Result<Vec<FlagRecord>, String> {
    match call::<_, (Result<Vec<FlagRecord>, String>,)>(to, "get_flags", (limit, None::<u64>)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("ADMIN_DB call failed ({code:?}): {message}")),
    }
}
