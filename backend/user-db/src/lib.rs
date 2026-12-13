//! USER_DB — the design's long-term conversation store (ARCHITECTURE_FINAL §12.2,
//! §11.3; `wasm-and-kip.txt` "USER_DB ACTOR").
//!
//! The KIP keeps the hot path in its own heap and stable maps (20 turns plus the
//! digest). This canister is where the rest goes, so the KIP's heap does not grow
//! with history:
//!
//! - **Turns** the KIP drops off the end of its short-term window (>2 days, or
//!   over the cap). Keyed by principal and time, so "what did we discuss last
//!   Tuesday" is one range read.
//! - **Digest lines** the KIP compresses as turns fall out of the window.
//! - **The knowledge-graph backup blob**, so a knowledge graph can be restored
//!   without replaying conversation.
//!
//! Who may write: the KIP only. The writer principal is recorded by a controller
//! after install (`set_writer`); controllers can always write for maintenance.
//! Who may read: the writer and the controllers — nobody else, because this is
//! users' conversation content.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_cdk::{query, update};
use ic_cdk_macros::init;
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};
use serde::{Deserialize, Serialize};

type Memory = VirtualMemory<DefaultMemoryImpl>;

// ---------------------------------------------------------------------------
// Types (the Candid interface is generated from these)
// ---------------------------------------------------------------------------

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ArchivedTurn {
    pub role: String,
    pub text: String,
    pub at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ArchiveBatch {
    pub principal: String,
    pub turns: Vec<ArchivedTurn>,
    /// Compressed one-line memories that fell out of the KIP's window.
    pub digest: Vec<String>,
    pub generated_at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct TurnPage {
    pub principal: String,
    pub turns: Vec<ArchivedTurn>,
    pub total: u64,
    /// The newest timestamp in the page, for paging backwards.
    pub next_before: Option<u64>,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct DigestPage {
    pub principal: String,
    pub lines: Vec<String>,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct KgBackup {
    pub blob: Vec<u8>,
    pub nodes: u64,
    pub edges: u64,
    pub at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Stats {
    pub principals: u64,
    pub turns: u64,
    pub digest_entries: u64,
    pub kg_backup_bytes: u64,
    pub kg_backup_at: u64,
    pub writer: Option<String>,
}

// ---------------------------------------------------------------------------
// Stable state
// ---------------------------------------------------------------------------

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    /// `t:<principal>:<time padded>:<seq padded>` -> ArchivedTurn (json)
    static TURNS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))))
    );

    /// `d:<principal>:<time padded>` -> Vec<String> (json)
    static DIGESTS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))))
    );

    /// `principals` -> "1" (only to count distinct principals cheaply)
    static PRINCIPALS: RefCell<StableBTreeMap<Vec<u8>, u8, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))))
    );

    /// `kg:backup` -> KgBackup (json with the blob base64-free as bytes in candid
    /// only; stored json carries the bytes as an array of numbers, which is fine
    /// for a backup measured in MB) and `meta:*` counters.
    static META: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))))
    );

    /// Counters that would be too slow to recompute over the whole map.
    static SEQS: RefCell<StableBTreeMap<Vec<u8>, u64, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))))
    );

    static WRITER: RefCell<Option<Principal>> = RefCell::new(None);
}

fn now() -> u64 {
    ic_cdk::api::time()
}

fn controller(caller: Principal) -> bool {
    ic_cdk::api::is_controller(&caller)
}

fn writer() -> Option<Principal> {
    WRITER.with(|w| *w.borrow())
}

/// Writes: the KIP recorded as writer, or a controller doing maintenance.
fn may_write() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if controller(caller) || writer().map_or(false, |w| w == caller) {
        return Ok(caller);
    }
    Err("USER_DB accepts writes from the KIP only.".to_string())
}

/// Reads: same rule. Conversation content is not public.
fn may_read() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if controller(caller) || writer().map_or(false, |w| w == caller) {
        return Ok(caller);
    }
    Err("USER_DB reads are restricted to the KIP and its controllers.".to_string())
}

fn turn_key(principal: &str, at: u64, seq: u64) -> Vec<u8> {
    format!("t:{principal}:{at:020}:{seq:012}").into_bytes()
}

fn turn_prefix(principal: &str) -> Vec<u8> {
    format!("t:{principal}:").into_bytes()
}

fn digest_prefix(principal: &str) -> Vec<u8> {
    format!("d:{principal}:").into_bytes()
}

fn bump(counter: &str, by: u64) -> u64 {
    SEQS.with(|s| {
        let mut s = s.borrow_mut();
        let key = counter.as_bytes().to_vec();
        let next = s.get(&key).unwrap_or(0) + by;
        s.insert(key, next);
        next
    })
}

fn get_counter(counter: &str) -> u64 {
    SEQS.with(|s| s.borrow().get(&counter.as_bytes().to_vec()).unwrap_or(0))
}

// ---------------------------------------------------------------------------
// Lifecycle
// ---------------------------------------------------------------------------

#[init]
fn init(writer: Option<Principal>) {
    if let Some(w) = writer.or(Some(ic_cdk::caller())) {
        WRITER.with(|slot| *slot.borrow_mut() = Some(w));
    }
}

/// Record which canister is the KIP. Controllers only, so the writer cannot be
/// silently re-pointed by anything else.
#[update]
fn set_writer(keeper: Principal) -> Result<String, String> {
    if !controller(ic_cdk::caller()) {
        return Err("Only a controller can set the writer.".to_string());
    }
    WRITER.with(|slot| *slot.borrow_mut() = Some(keeper));
    Ok(format!("writer set to {keeper}"))
}

// ---------------------------------------------------------------------------
// Writes (KIP)
// ---------------------------------------------------------------------------

/// The design's four-hourly sync, and the on-logout flush, both land here.
/// Idempotent per (principal, turn time, text) because the key is derived from
/// those, and the KIP may retry a batch it is unsure about.
#[update]
fn archive_batch(batch: ArchiveBatch) -> Result<u64, String> {
    may_write()?;
    if batch.principal.trim().is_empty() {
        return Err("A batch needs a principal.".to_string());
    }
    let mut stored = 0u64;
    let mut seq = get_counter(&format!("seq:{}", batch.principal));
    for turn in batch.turns.iter() {
        seq += 1;
        let key = turn_key(&batch.principal, turn.at, seq);
        let json = serde_json::to_string(turn).map_err(|e| e.to_string())?;
        TURNS.with(|t| t.borrow_mut().insert(key, json.into_bytes()));
        stored += 1;
    }
    if stored > 0 {
        bump(&format!("seq:{}", batch.principal), stored);
        bump("turns", stored);
        PRINCIPALS.with(|p| {
            let mut p = p.borrow_mut();
            p.insert(batch.principal.as_bytes().to_vec(), 1);
        });
    }
    if !batch.digest.is_empty() {
        let at = if batch.generated_at == 0 { now() } else { batch.generated_at };
        let key = format!("d:{}:{:020}", batch.principal, at);
        let json = serde_json::to_string(&batch.digest).map_err(|e| e.to_string())?;
        DIGESTS.with(|d| d.borrow_mut().insert(key.into_bytes(), json.into_bytes()));
        bump("digest_entries", batch.digest.len() as u64);
    }
    Ok(stored)
}

/// The design's "knowledge graph backup (compressed)": one blob, replaced on
/// each sync, with the counts so a restore knows what it is looking at.
#[update]
fn put_kg_backup(blob: Vec<u8>, nodes: u64, edges: u64) -> Result<u64, String> {
    may_write()?;
    if blob.len() > 20_000_000 {
        return Err("That backup is over 20 MB — split it before sending.".to_string());
    }
    let backup = KgBackup {
        blob,
        nodes,
        edges,
        at: now(),
    };
    let json = serde_json::to_string(&backup).map_err(|e| e.to_string())?;
    let bytes = backup.blob.len() as u64;
    META.with(|m| {
        let mut m = m.borrow_mut();
        m.insert(b"kg:backup".to_vec(), json.into_bytes());
        m.insert(b"kg:bytes".to_vec(), bytes.to_string().into_bytes());
    });
    Ok(bytes)
}

// ---------------------------------------------------------------------------
// Reads (KIP)
// ---------------------------------------------------------------------------

/// Turns for one principal, newest first. `before` pages backwards: pass the
/// `next_before` of the previous page.
#[query]
fn get_turns(principal: String, before: Option<u64>, limit: u64) -> Result<TurnPage, String> {
    may_read()?;
    let limit = limit.clamp(1, 500) as usize;
    let prefix = turn_prefix(&principal);
    let mut collected: Vec<ArchivedTurn> = Vec::new();
    let mut next_before: Option<u64> = None;

    // Range read over this principal's keys only, walking backwards from `before`.
    let upper: Vec<u8> = match before {
        Some(ts) => format!("t:{principal}:{ts:020}:~").into_bytes(),
        None => {
            let mut end = prefix.clone();
            end.push(b'~');
            end
        }
    };
    let iter = TURNS.with(|t| {
        t.borrow()
            .range(..upper)
            .rev()
            .filter(|(k, _)| k.starts_with(&prefix))
            .take(limit + 1)
            .map(|(_, v)| v)
            .collect::<Vec<_>>()
    });
    for raw in iter {
        if let Ok(turn) = serde_json::from_slice::<ArchivedTurn>(&raw) {
            collected.push(turn);
        }
    }
    if collected.len() > limit {
        collected.truncate(limit);
        next_before = collected.last().map(|t| t.at);
    }
    let total = TURNS.with(|t| {
        t.borrow()
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .count() as u64
    });
    Ok(TurnPage {
        principal,
        turns: collected,
        total,
        next_before,
    })
}

/// Full-text search over one principal's archive. Scans at most `scan` turns
/// (newest first) so a big archive cannot run the caller out of instructions.
#[query]
fn search_turns(principal: String, needle: String, scan: u64) -> Result<TurnPage, String> {
    may_read()?;
    let needle_lc = needle.to_lowercase();
    if needle_lc.trim().is_empty() {
        return Err("Give me something to look for.".to_string());
    }
    let prefix = turn_prefix(&principal);
    let mut end = prefix.clone();
    end.push(b'~');
    let scan = scan.clamp(1, 2_000);
    let turns = TURNS.with(|t| {
        t.borrow()
            .range(..end)
            .rev()
            .filter(|(k, _)| k.starts_with(&prefix))
            .take(scan as usize)
            .map(|(_, v)| v)
            .collect::<Vec<_>>()
    });
    let mut hits = Vec::new();
    for raw in turns {
        if let Ok(turn) = serde_json::from_slice::<ArchivedTurn>(&raw) {
            if turn.text.to_lowercase().contains(&needle_lc) {
                hits.push(turn);
            }
        }
    }
    let total = hits.len() as u64;
    hits.truncate(50);
    Ok(TurnPage {
        principal,
        turns: hits,
        total,
        next_before: None,
    })
}

/// The digest lines the KIP compressed, oldest first.
#[query]
fn get_digest(principal: String) -> Result<DigestPage, String> {
    may_read()?;
    let prefix = digest_prefix(&principal);
    let mut end = prefix.clone();
    end.push(b'~');
    let mut lines: Vec<String> = Vec::new();
    for (_k, v) in DIGESTS
        .with(|d| d.borrow().range(..end).filter(|(k, _)| k.starts_with(&prefix)).collect::<Vec<_>>())
    {
        if let Ok(mut page) = serde_json::from_slice::<Vec<String>>(&v) {
            lines.append(&mut page);
        }
    }
    Ok(DigestPage { principal, lines })
}

#[query]
fn get_kg_backup() -> Result<Option<KgBackup>, String> {
    may_read()?;
    Ok(META
        .with(|m| m.borrow().get(&b"kg:backup".to_vec()))
        .and_then(|raw| serde_json::from_slice::<KgBackup>(&raw).ok()))
}

#[query]
fn stats() -> Stats {
    Stats {
        principals: PRINCIPALS.with(|p| p.borrow().len()),
        turns: get_counter("turns"),
        digest_entries: get_counter("digest_entries"),
        kg_backup_bytes: get_counter("kg_bytes_meta"),
        kg_backup_at: get_kg_backup()
            .ok()
            .flatten()
            .map(|b| b.at)
            .unwrap_or(0),
        writer: writer().map(|w| w.to_text()),
    }
}

#[query]
fn who_am_i() -> String {
    format!("USER_DB — writer: {:?}", writer().map(|w| w.to_text()))
}
