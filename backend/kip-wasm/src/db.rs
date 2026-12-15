//! `db.rs` — the canisters beside the KIP.
//!
//! Six canisters, three of them the product: the frontend, the KIP, and
//! ADMIN_DB (flags, Gospel versions, the skill registry). The other three are
//! stores, not brains: USER_DB archives old turns, file storage holds uploads,
//! and the API proxy is the only door to Anthropic and speech. Ordinary chat
//! does not go through the proxy. The vector canisters are not part of this.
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
/// Gospel versions and skills are served by ADMIN_DB. `yawyu` was the separate
/// skills canister; it is no longer the default.
pub const SKILLS_DB_DEFAULT: &str = ADMIN_DB_DEFAULT;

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

/// Empty until `set_db_ids` records the canister created for this role.
pub fn file_storage() -> Option<Principal> {
    resolve("file_storage", "")
}

pub fn api_proxy() -> Option<Principal> {
    resolve("api_proxy", "")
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

pub async fn file_put(
    to: Principal,
    owner: String,
    id: String,
    name: String,
    content_type: String,
    bytes: Vec<u8>,
) -> Result<(), String> {
    match call::<_, (Result<(), String>,)>(
        to,
        "put_file",
        (owner, id, name, content_type, bytes),
    )
    .await
    {
        Ok((Ok(()),)) => Ok(()),
        Ok((Err(e),)) => Err(e),
        Err((code, message)) => Err(format!("file storage call failed ({code:?}): {message}")),
    }
}

pub async fn file_get(to: Principal, owner: String, id: String) -> Result<Vec<u8>, String> {
    match call::<_, (Result<Vec<u8>, String>,)>(to, "get_file", (owner, id)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("file storage call failed ({code:?}): {message}")),
    }
}

pub async fn file_delete(to: Principal, owner: String, id: String) -> Result<(), String> {
    match call::<_, (Result<(), String>,)>(to, "delete_file", (owner, id)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("file storage call failed ({code:?}): {message}")),
    }
}

pub async fn proxy_ping(to: Principal) -> Result<String, String> {
    match call::<_, (String,)>(to, "ping", ()).await {
        Ok((text,)) => Ok(text),
        Err((code, message)) => Err(format!("API proxy call failed ({code:?}): {message}")),
    }
}

/// Explicit model call. `send_message` does not use this.
pub async fn proxy_complete(to: Principal, model: String, prompt: String) -> Result<String, String> {
    match call::<_, (Result<String, String>,)>(to, "complete", (model, prompt)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("API proxy call failed ({code:?}): {message}")),
    }
}

/// One flag row, for the admin view straight from ADMIN_DB.
pub async fn flags(to: Principal, limit: u64) -> Result<Vec<FlagRecord>, String> {
    match call::<_, (Result<Vec<FlagRecord>, String>,)>(to, "get_flags", (limit, None::<u64>)).await {
        Ok((result,)) => result,
        Err((code, message)) => Err(format!("ADMIN_DB call failed ({code:?}): {message}")),
    }
}
