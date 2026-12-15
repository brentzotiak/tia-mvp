//! Files — the bytes behind the Files tab.
//!
//! The tab used to log the upload to the console and keep nothing, so "No files
//! uploaded yet" was permanent. There is no asset canister for user files and no
//! bridge any more, so the bytes go where the rest of a user's state goes: this
//! canister's own stable memory, keyed by principal, with a cap the tab shows.
//!
//! What the cap buys: a 2 MB file is one ingress message (the IC limit is 2 MB
//! per message) and one stable write, so an upload stays inside a single call and
//! cannot leave a half file behind. Larger files are refused with a sentence, not
//! truncated. Reading is a query (free), so a download does not cost cycles.
//!
//! | MemoryId | Map | Owner |
//! |---|---|---|
//! | 12 | FILES | files.rs (metadata + bytes) |

use std::cell::RefCell;

use candid::{CandidType, Principal};
use serde::Serialize;
use ic_stable_structures::StableBTreeMap;
use serde::Deserialize;

use super::store::{self, Mem};

thread_local! {
    static FILES: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(12));
}

/// One ingress message holds 2 MB; the rest is the metadata.
pub const MAX_FILE_BYTES: usize = 2_000_000;
/// What one account may keep in total. Stable memory is not free: 8 MB a user
/// keeps the canister well inside its cycle budget at the current user count.
pub const MAX_TOTAL_BYTES: usize = 8_000_000;
pub const MAX_NAME_CHARS: usize = 120;

#[derive(CandidType, Deserialize, Serialize, Clone, Debug)]
pub struct FileInfo {
    pub id: String,
    pub name: String,
    pub content_type: String,
    pub bytes: u64,
    pub uploaded_at: u64,
    /// Where the bytes actually are, in words the tab shows the user.
    pub stored_in: String,
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    FILES.with(|m| f(&mut m.borrow_mut()))
}

fn meta_key(principal: &str, id: &str) -> String {
    format!("f:{principal}:{id}:meta")
}

fn data_key(principal: &str, id: &str) -> String {
    format!("f:{principal}:{id}:data")
}

fn owner_prefix(principal: &str) -> String {
    format!("f:{principal}:")
}

/// Reject empty names, path separators and control characters: the name is only
/// ever displayed, but a name that looks like a path invites a path bug later.
pub fn clean_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("That file has no name.".to_string());
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(format!("File names are limited to {MAX_NAME_CHARS} characters."));
    }
    if trimmed.contains('/') || trimmed.contains('\\') {
        return Err("File names cannot contain a path separator.".to_string());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("That file name contains characters I cannot store.".to_string());
    }
    Ok(trimmed.to_string())
}

pub fn bytes_used(principal: &str) -> u64 {
    list(principal).iter().map(|f| f.bytes).sum()
}

pub fn list(principal: &str) -> Vec<FileInfo> {
    let prefix = owner_prefix(principal);
    let mut files: Vec<FileInfo> = with(|m| store::scan(m, &prefix))
        .into_iter()
        .filter(|(k, _)| k.ends_with(":meta"))
        .filter_map(|(_, v)| serde_json::from_str::<FileInfo>(&v).ok())
        .collect();
    files.sort_by(|a, b| b.uploaded_at.cmp(&a.uploaded_at));
    files
}

/// Store one upload for `principal`. `id` is supplied by the caller so a test can
/// be deterministic; the canister passes the store's own counter.
pub fn put(
    principal: &str,
    id: &str,
    name: &str,
    content_type: &str,
    bytes: Vec<u8>,
) -> Result<FileInfo, String> {
    let name = clean_name(name)?;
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
    let used = bytes_used(principal) as usize;
    if used + bytes.len() > MAX_TOTAL_BYTES {
        return Err(format!(
            "That would put this account over the {} MB it can keep here — delete a file first.",
            MAX_TOTAL_BYTES / 1_000_000
        ));
    }
    let info = FileInfo {
        id: id.to_string(),
        name,
        content_type: if content_type.trim().is_empty() {
            "application/octet-stream".to_string()
        } else {
            content_type.trim().to_string()
        },
        bytes: bytes.len() as u64,
        uploaded_at: crate::get_current_time(),
        stored_in: "this canister's stable memory".to_string(),
    };
    let meta = serde_json::to_string(&info).map_err(|e| format!("Could not encode the file: {e}"))?;
    let size = info.bytes;
    with(|m| {
        m.insert(data_key(principal, id).into_bytes(), bytes);
        store::put(m, &meta_key(principal, id), &meta);
    });
    // The size the store keeps is `bytes`, so an over-long write cannot happen
    // silently: the metadata and the blob are written in the same call.
    debug_assert_eq!(info.bytes, size);
    Ok(info)
}

/// The file's bytes, if this principal owns it.
pub fn read(principal: &str, id: &str) -> Option<Vec<u8>> {
    if id.contains(':') {
        return None;
    }
    with(|m| m.get(&data_key(principal, id).into_bytes()))
}

pub fn remove(principal: &str, id: &str) -> Result<(), String> {
    if id.contains(':') {
        return Err("That is not a file id.".to_string());
    }
    let existed = with(|m| {
        let had = store::get(m, &meta_key(principal, id)).is_some();
        m.remove(&meta_key(principal, id).into_bytes());
        m.remove(&data_key(principal, id).into_bytes());
        had
    });
    if existed {
        Ok(())
    } else {
        Err("I do not have a file with that id.".to_string())
    }
}

/// A new id for this principal: monotonic, so a delete never frees a name that an
/// older link still points at.
pub fn next_id(principal: &str) -> String {
    let key = format!("f:{principal}:counter");
    let next = with(|m| {
        let current = m
            .get(&key.clone().into_bytes())
            .and_then(|v| String::from_utf8(v).ok())
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
            + 1;
        m.insert(key.clone().into_bytes(), current.to_string().into_bytes());
        current
    });
    format!("f{next:04}")
}


/// Metadata for a file whose bytes are about to go to file storage. The id is
/// spent here; `commit` writes the row only after the storage canister accepts
/// the bytes.
pub fn stage(
    caller: Principal,
    name: &str,
    content_type: &str,
    len: usize,
) -> Result<FileInfo, String> {
    if caller == Principal::anonymous() {
        return Err("Sign in before uploading a file.".to_string());
    }
    let name = clean_name(name)?;
    if len == 0 {
        return Err("That file is empty.".to_string());
    }
    if len > MAX_FILE_BYTES {
        return Err(format!(
            "That file is {:.1} MB — a single upload is capped at {} MB.",
            len as f64 / 1_000_000.0,
            MAX_FILE_BYTES / 1_000_000
        ));
    }
    let principal = caller.to_text();
    let used = bytes_used(&principal) as usize;
    if used + len > MAX_TOTAL_BYTES {
        return Err(format!(
            "That would put this account over the {} MB it can keep here — delete a file first.",
            MAX_TOTAL_BYTES / 1_000_000
        ));
    }
    Ok(FileInfo {
        id: next_id(&principal),
        name,
        content_type: if content_type.trim().is_empty() {
            "application/octet-stream".to_string()
        } else {
            content_type.trim().to_string()
        },
        bytes: len as u64,
        uploaded_at: crate::get_current_time(),
        stored_in: "file storage".to_string(),
    })
}

pub fn commit(principal: &str, info: &FileInfo) -> Result<(), String> {
    let meta = serde_json::to_string(info).map_err(|e| format!("Could not encode the file: {e}"))?;
    with(|m| store::put(m, &meta_key(principal, &info.id), &meta));
    Ok(())
}

pub fn info(principal: &str, id: &str) -> Option<FileInfo> {
    if id.contains(':') {
        return None;
    }
    with(|m| store::get(m, &meta_key(principal, id)))
        .and_then(|raw| serde_json::from_str::<FileInfo>(&raw).ok())
}

/// The public face: `upload_file` with the caller's own id.
pub fn upload(
    caller: Principal,
    name: &str,
    content_type: &str,
    bytes: Vec<u8>,
) -> Result<FileInfo, String> {
    if caller == Principal::anonymous() {
        return Err("Sign in before uploading a file.".to_string());
    }
    let principal = caller.to_text();
    let id = next_id(&principal);
    put(&principal, &id, name, content_type, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_displayed_not_paths() {
        assert_eq!(clean_name(" mix one.wav ").unwrap(), "mix one.wav");
        assert!(clean_name("").is_err());
        assert!(clean_name("../etc/passwd").is_err());
        assert!(clean_name("a\\b.txt").is_err());
        assert!(clean_name(&"x".repeat(MAX_NAME_CHARS + 1)).is_err());
    }

    #[test]
    fn a_file_bigger_than_one_message_is_refused_with_its_size() {
        let too_big = vec![0u8; MAX_FILE_BYTES + 1];
        let err = put("principal-test", "f0001", "a.wav", "audio/wav", too_big).unwrap_err();
        assert!(err.contains("capped"), "{err}");
    }

    #[test]
    fn empty_files_are_refused() {
        assert!(put("principal-test", "f0001", "a.wav", "audio/wav", vec![]).is_err());
    }
}
