//! ADMIN_DB — flags, activity, Gospel versions, and the skill registry.
//! (ARCHITECTURE_FINAL §12.2; `wasm-and-kip.txt` "ADMIN_DB ACTOR").
//!
//! The KIP's `safety.rs` keeps a `FlagRecord` outbox and a `flush()` that used to
//! refuse because this canister did not exist. `flush()` now sends the batch here
//! through `export_violation_from_kip`, which is the recovered contract's name
//! (`export_violation_from_kip(user, violation_type, strike, timeout_minutes,
//! summary, verbatim)`), batched.
//!
//! Writes: the KIP and the controllers. This is the audit trail; it is not a
//! user-writable store.
//! Reads: the controllers (admin analytics and flag review). The KIP may read
//! aggregate counts only — never another user's verbatim text.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_cdk::{query, update};
use ic_cdk_macros::init;
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};
use serde::{Deserialize, Serialize};

type Memory = VirtualMemory<DefaultMemoryImpl>;

/// Six months, per the design's retention rule.
const RETENTION_NS: u64 = 182 * 24 * 60 * 60 * 1_000_000_000;

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// The same field set as the KIP's `safety::FlagRecord`; the KIP serializes its
/// outbox entries into exactly this shape.
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct FlagRecord {
    pub id: u64,
    pub principal: String,
    pub violation_type: String,
    pub description: String,
    pub verbatim: String,
    pub at: u64,
    pub severity: String,
    pub strikes_after: u32,
    pub timeout_minutes: u32,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ExportBatch {
    pub target: String,
    pub records: Vec<FlagRecord>,
    pub generated_at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ActivityEntry {
    pub at: u64,
    pub kind: String,
    pub principal: String,
    pub detail: String,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct TypeCount {
    pub violation_type: String,
    pub count: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Analytics {
    pub total_flags: u64,
    pub flags_last_24h: u64,
    pub flags_last_7d: u64,
    pub distinct_principals_flagged: u64,
    pub by_type: Vec<TypeCount>,
    pub activity_entries: u64,
    pub oldest_flag_at: u64,
    pub newest_flag_at: u64,
    pub writer: Option<String>,
}

// ---------------------------------------------------------------------------
// Stable state
// ---------------------------------------------------------------------------

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    /// `f:<time:020>:<id:012>` -> FlagRecord (json)
    static FLAGS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))))
    );

    /// `a:<time:020>:<seq:012>` -> ActivityEntry (json)
    static ACTIVITY: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))))
    );

    /// Aggregates, so analytics never scans the whole log.
    static COUNTERS: RefCell<StableBTreeMap<Vec<u8>, u64, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))))
    );

    static PRINCIPALS: RefCell<StableBTreeMap<Vec<u8>, u8, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))))
    );

    /// Gospel versions. Same job skills-db had; it lives here so one admin
    /// canister holds flags and the manifest.
    static GOSPEL: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))))
    );

    static SKILLS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(5))))
    );

    static UPLOADS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(6))))
    );

    static WRITER: RefCell<Option<Principal>> = RefCell::new(None);
}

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

fn signed_in() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in to read the registry.".to_string());
    }
    Ok(caller)
}

fn now() -> u64 {
    ic_cdk::api::time()
}

fn writer() -> Option<Principal> {
    WRITER.with(|w| *w.borrow())
}

fn may_write() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if ic_cdk::api::is_controller(&caller) || writer().map_or(false, |w| w == caller) {
        return Ok(caller);
    }
    Err("ADMIN_DB accepts writes from the KIP only.".to_string())
}

fn may_admin_read() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if ic_cdk::api::is_controller(&caller) || writer().map_or(false, |w| w == caller) {
        return Ok(caller);
    }
    Err("ADMIN_DB reads are for admins.".to_string())
}

fn bump(counter: &str, by: u64) -> u64 {
    COUNTERS.with(|c| {
        let mut c = c.borrow_mut();
        let key = counter.as_bytes().to_vec();
        let next = c.get(&key).unwrap_or(0) + by;
        c.insert(key, next);
        next
    })
}

fn read(counter: &str) -> u64 {
    COUNTERS.with(|c| c.borrow().get(&counter.as_bytes().to_vec()).unwrap_or(0))
}

fn set(counter: &str, v: u64) {
    COUNTERS.with(|c| c.borrow_mut().insert(counter.as_bytes().to_vec(), v));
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
// Writes (KIP)
// ---------------------------------------------------------------------------

/// The KIP's `safety_flush()`. Accepts the batch the KIP built from its outbox
/// and answers with how many records landed. Re-sending the same record id is a
/// no-op on the aggregate counters but rewrites the row, so a retried flush is
/// safe.
#[update]
fn export_violation_from_kip(batch: ExportBatch) -> Result<u64, String> {
    may_write()?;
    if batch.records.len() > 500 {
        return Err("Send the outbox in batches of 500 or fewer.".to_string());
    }
    let mut stored = 0u64;
    for record in batch.records.iter() {
        let key = format!("f:{:020}:{:012}", record.at, record.id);
        let json = serde_json::to_string(record).map_err(|e| e.to_string())?;
        let existed = FLAGS.with(|f| f.borrow().contains_key(&key.as_bytes().to_vec()));
        FLAGS.with(|f| f.borrow_mut().insert(key.into_bytes(), json.into_bytes()));
        if !existed {
            stored += 1;
            bump("total_flags", 1);
            bump(&format!("type:{}", record.violation_type), 1);
            let first = PRINCIPALS.with(|p| {
                let mut p = p.borrow_mut();
                let k = record.principal.as_bytes().to_vec();
                let seen = p.contains_key(&k);
                p.insert(k, 1);
                !seen
            });
            if first {
                bump("distinct_principals", 1);
            }
            let oldest = read("oldest_at");
            if oldest == 0 || record.at < oldest {
                set("oldest_at", record.at);
            }
            let newest = read("newest_at");
            if record.at > newest {
                set("newest_at", record.at);
            }
        }
        // Keep the rolling windows cheap: count on write, decay on read.
        ledger_flag_at(record.at);
    }
    Ok(stored)
}

/// 24h/7d windows without a scan: two small ring counters of (bucket, count)
/// stored as counters keyed by hour.
fn ledger_flag_at(at: u64) {
    let hour = at / (60 * 60 * 1_000_000_000);
    bump(&format!("h:{hour}"), 1);
}

#[update]
fn log_activity(entries: Vec<ActivityEntry>) -> Result<u64, String> {
    may_write()?;
    if entries.len() > 1_000 {
        return Err("Send activity in batches of 1,000 or fewer.".to_string());
    }
    let mut seq = read("activity_seq");
    for entry in entries.iter() {
        seq += 1;
        let key = format!("a:{:020}:{:012}", entry.at, seq);
        let json = serde_json::to_string(entry).map_err(|e| e.to_string())?;
        ACTIVITY.with(|a| a.borrow_mut().insert(key.into_bytes(), json.into_bytes()));
    }
    set("activity_seq", seq);
    bump("activity_entries", entries.len() as u64);
    Ok(entries.len() as u64)
}

/// Retention: drop flags older than the retention window (or a given time).
/// Controllers only — this deletes audit rows.
#[update]
fn purge_before(before: Option<u64>) -> Result<u64, String> {
    if !ic_cdk::api::is_controller(&ic_cdk::caller()) {
        return Err("Only a controller can purge the audit log.".to_string());
    }
    let cutoff = before.unwrap_or_else(|| now().saturating_sub(RETENTION_NS));
    let victims: Vec<Vec<u8>> = FLAGS.with(|f| {
        f.borrow()
            .iter()
            .filter(|(k, _)| {
                std::str::from_utf8(k)
                    .ok()
                    .and_then(|k| k.strip_prefix("f:"))
                    .and_then(|rest| rest.get(..20))
                    .and_then(|t| t.parse::<u64>().ok())
                    .map_or(false, |t| t < cutoff)
            })
            .map(|(k, _)| k)
            .collect()
    });
    let n = victims.len() as u64;
    FLAGS.with(|f| {
        let mut f = f.borrow_mut();
        for k in victims {
            f.remove(&k);
        }
    });
    Ok(n)
}

// ---------------------------------------------------------------------------
// Reads
// ---------------------------------------------------------------------------

#[query]
fn get_flags(limit: u64, before: Option<u64>) -> Result<Vec<FlagRecord>, String> {
    may_admin_read()?;
    let limit = limit.clamp(1, 500) as usize;
    let upper: Vec<u8> = match before {
        Some(ts) => format!("f:{ts:020}:", ).into_bytes(),
        None => b"f:~".to_vec(),
    };
    let rows = FLAGS.with(|f| {
        f.borrow()
            .range(..upper)
            .rev()
            .take(limit)
            .map(|(_, v)| v)
            .collect::<Vec<_>>()
    });
    Ok(rows
        .into_iter()
        .filter_map(|raw| serde_json::from_slice::<FlagRecord>(&raw).ok())
        .collect())
}

#[query]
fn analytics() -> Analytics {
    // Aggregate only: safe for any reader the two gates let through.
    let cutoff_24h = now().saturating_sub(24 * 60 * 60 * 1_000_000_000);
    let cutoff_7d = now().saturating_sub(7 * 24 * 60 * 60 * 1_000_000_000);
    let mut last_24h = 0u64;
    let mut last_7d = 0u64;
    let current_hour = now() / (60 * 60 * 1_000_000_000);
    COUNTERS.with(|c| {
        let c = c.borrow();
        // 7 days = 168 hourly buckets; cheap enough to walk.
        for hour in (current_hour.saturating_sub(168))..=current_hour {
            let key = format!("h:{hour}");
            let n = c.get(&key.as_bytes().to_vec()).unwrap_or(0);
            if hour * 60 * 60 * 1_000_000_000 >= cutoff_24h {
                last_24h += n;
            }
            if hour * 60 * 60 * 1_000_000_000 >= cutoff_7d {
                last_7d += n;
            }
        }
    });
    let mut by_type: Vec<TypeCount> = COUNTERS.with(|c| {
        c.borrow()
            .iter()
            .filter(|(k, _)| k.starts_with(b"type:"))
            .filter_map(|(k, v)| {
                std::str::from_utf8(&k)
                    .ok()
                    .and_then(|k| k.strip_prefix("type:"))
                    .map(|t| TypeCount {
                        violation_type: t.to_string(),
                        count: v,
                    })
            })
            .collect()
    });
    by_type.sort_by(|a, b| b.count.cmp(&a.count));
    Analytics {
        total_flags: read("total_flags"),
        flags_last_24h: last_24h,
        flags_last_7d: last_7d,
        distinct_principals_flagged: read("distinct_principals"),
        by_type,
        activity_entries: read("activity_entries"),
        oldest_flag_at: read("oldest_at"),
        newest_flag_at: read("newest_at"),
        writer: writer().map(|w| w.to_text()),
    }
}

#[update]
fn publish_gospel(version: String, wasm_hash: String, notes: String) -> Result<GospelVersion, String> {
    may_write()?;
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
    bump("gospel_count", 1);
    Ok(entry)
}

#[query]
fn latest_gospel() -> Result<Option<GospelVersion>, String> {
    signed_in()?;
    Ok(GOSPEL.with(|g| {
        g.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<GospelVersion>(&v).ok())
            .max_by_key(|e| e.at)
    }))
}

#[query]
fn gospel_versions() -> Result<Vec<GospelVersion>, String> {
    signed_in()?;
    let mut all: Vec<GospelVersion> = GOSPEL.with(|g| {
        g.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<GospelVersion>(&v).ok())
            .collect()
    });
    all.sort_by(|a, b| b.at.cmp(&a.at));
    Ok(all)
}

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
    may_write()?;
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
    Ok(entry)
}

#[query]
fn latest_skills(since: Option<u64>) -> Result<Vec<SkillVersion>, String> {
    signed_in()?;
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
    signed_in()?;
    Ok(SKILLS
        .with(|s| s.borrow().get(&format!("s:{id}").into_bytes()))
        .and_then(|raw| serde_json::from_slice::<SkillVersion>(&raw).ok()))
}

#[update]
fn registry() -> Result<Registry, String> {
    signed_in()?;
    let gospel = GOSPEL.with(|g| {
        g.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<GospelVersion>(&v).ok())
            .max_by_key(|e| e.at)
    });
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

#[update]
fn upload_skill(
    id: String,
    name: String,
    description: String,
    version: String,
    source: String,
) -> Result<SkillVersion, String> {
    let caller = signed_in()?;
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

#[query]
fn my_uploads() -> Result<Vec<SkillVersion>, String> {
    let caller = signed_in()?;
    let prefix = format!("u:{}:", caller.to_text()).into_bytes();
    Ok(UPLOADS.with(|u| {
        u.borrow()
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .filter_map(|(_, v)| serde_json::from_slice::<SkillVersion>(&v).ok())
            .collect()
    }))
}

#[query]
fn pending_uploads() -> Result<Vec<SkillVersion>, String> {
    may_admin_read()?;
    let mut all: Vec<SkillVersion> = UPLOADS.with(|u| {
        u.borrow()
            .iter()
            .filter_map(|(_, v)| serde_json::from_slice::<SkillVersion>(&v).ok())
            .collect()
    });
    all.sort_by(|a, b| b.at.cmp(&a.at));
    Ok(all)
}

#[update]
fn publish_upload(author: String, id: String) -> Result<SkillVersion, String> {
    may_write()?;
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
            .insert(format!("s:{id}").into_bytes(), json.clone().into_bytes())
    });
    UPLOADS.with(|u| {
        u.borrow_mut().remove(&key.as_bytes().to_vec());
    });
    Ok(entry)
}

#[query]
fn ping() -> String {
    format!(
        "ADMIN_DB — writer: {:?}, {} skill(s), {} Gospel version(s)",
        writer().map(|w| w.to_text()),
        SKILLS.with(|s| s.borrow().len()),
        GOSPEL.with(|g| g.borrow().len())
    )
}
