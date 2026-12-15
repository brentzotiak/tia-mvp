//! File storage. The bytes behind the Files tab live here so the KIP does not
//! fill up with uploads. The KIP is the only writer: it passes the user's
//! principal, and this canister never trusts the caller as the owner.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_cdk::{query, update};
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};
use serde::{Deserialize, Serialize};

type Memory = VirtualMemory<DefaultMemoryImpl>;

const MAX_FILE_BYTES: usize = 2_000_000;
const MAX_TOTAL_BYTES: usize = 8_000_000;

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct FileInfo {
    pub id: String,
    pub name: String,
    pub content_type: String,
    pub bytes: u64,
    pub uploaded_at: u64,
    pub stored_in: String,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static FILES: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))))
    );

    static META: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))))
    );
}

fn now() -> u64 {
    ic_cdk::api::time()
}

fn writer() -> Option<Principal> {
    META.with(|m| {
        m.borrow()
            .get(&b"writer".to_vec())
            .and_then(|raw| String::from_utf8(raw).ok())
            .and_then(|text| Principal::from_text(text).ok())
    })
}

fn may_write() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if ic_cdk::api::is_controller(&caller) || writer().map_or(false, |w| w == caller) {
        return Ok(caller);
    }
    Err("File storage accepts writes from the KIP only.".to_string())
}

fn data_key(owner: &str, id: &str) -> Vec<u8> {
    format!("d:{owner}:{id}").into_bytes()
}

fn meta_key(owner: &str, id: &str) -> Vec<u8> {
    format!("m:{owner}:{id}").into_bytes()
}

fn used(owner: &str) -> usize {
    let prefix = format!("m:{owner}:").into_bytes();
    META.with(|m| {
        m.borrow()
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .filter_map(|(_, v)| serde_json::from_slice::<FileInfo>(&v).ok())
            .map(|info| info.bytes as usize)
            .sum()
    })
}

#[update]
fn set_writer(keeper: Principal) -> Result<String, String> {
    if !ic_cdk::api::is_controller(&ic_cdk::caller()) {
        return Err("Only a controller can set the writer.".to_string());
    }
    META.with(|m| {
        m.borrow_mut()
            .insert(b"writer".to_vec(), keeper.to_text().into_bytes());
    });
    Ok(format!("writer set to {keeper}"))
}

#[update]
fn put_file(
    owner: String,
    id: String,
    name: String,
    content_type: String,
    bytes: Vec<u8>,
) -> Result<(), String> {
    may_write()?;
    if owner.trim().is_empty() || id.trim().is_empty() || id.contains(':') {
        return Err("That file is missing an owner or an id.".to_string());
    }
    if bytes.is_empty() {
        return Err("That file is empty.".to_string());
    }
    if bytes.len() > MAX_FILE_BYTES {
        return Err(format!(
            "That file is {:.1} MB — a single upload is capped at {} MB.",
            bytes.len() as f64 / 1_000_000.0,
            MAX_FILE_BYTES / 1_000_000
        ));
    }
    let replacing = META
        .with(|m| m.borrow().get(&meta_key(&owner, &id)))
        .and_then(|raw| serde_json::from_slice::<FileInfo>(&raw).ok())
        .map(|info| info.bytes as usize)
        .unwrap_or(0);
    let used = used(&owner).saturating_sub(replacing);
    if used + bytes.len() > MAX_TOTAL_BYTES {
        return Err(format!(
            "That would put this account over the {} MB it can keep in file storage.",
            MAX_TOTAL_BYTES / 1_000_000
        ));
    }
    let info = FileInfo {
        id: id.clone(),
        name,
        content_type,
        bytes: bytes.len() as u64,
        uploaded_at: now(),
        stored_in: "file storage".to_string(),
    };
    let meta = serde_json::to_vec(&info).map_err(|e| e.to_string())?;
    FILES.with(|f| {
        f.borrow_mut().insert(data_key(&owner, &id), bytes);
    });
    META.with(|m| {
        m.borrow_mut().insert(meta_key(&owner, &id), meta);
    });
    Ok(())
}

#[update]
fn get_file(owner: String, id: String) -> Result<Vec<u8>, String> {
    may_write()?;
    FILES
        .with(|f| f.borrow().get(&data_key(&owner, &id)))
        .ok_or_else(|| "I do not have a file with that id.".to_string())
}

#[update]
fn delete_file(owner: String, id: String) -> Result<(), String> {
    may_write()?;
    let had = META.with(|m| m.borrow_mut().remove(&meta_key(&owner, &id)).is_some());
    FILES.with(|f| {
        f.borrow_mut().remove(&data_key(&owner, &id));
    });
    if had {
        Ok(())
    } else {
        Err("I do not have a file with that id.".to_string())
    }
}

#[query]
fn ping() -> String {
    let files = META.with(|m| {
        m.borrow()
            .iter()
            .filter(|(k, _)| k.starts_with(b"m:"))
            .count()
    });
    format!(
        "FILE_STORAGE — writer: {:?}, {files} file(s)",
        writer().map(|w| w.to_text())
    )
}
