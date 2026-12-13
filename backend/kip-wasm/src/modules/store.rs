//! Shared stable-memory store for the ten modules.
//!
//! Each module gets its own virtual memory from the canister's `MemoryManager`,
//! which is the wasm equivalent of the fixed stable-memory offsets in
//! `docs/ARCHITECTURE_FINAL_2026-12-13.md` §12 ("Gospel 0-1 MB, Safety_OS 1-2 MB,
//! … Knowledge Graph 10 MB-500 GB"): one map per module, so a module's data
//! cannot be corrupted by another module's key layout, and an upgrade keeps all
//! of it.
//!
//! Rebuilt from spec: the recovered fragments call `StableBTreeMap::init(memory)`
//! directly but never show the module-to-offset wiring, so the table below is
//! ours. It is kept in one place so the offset map stays readable.
//!
//! | MemoryId | Map | Owner |
//! |---|---|---|
//! | 0 | USERS | lib.rs (user records) |
//! | 1 | SESSIONS | lib.rs (sessions) |
//! | 2 | STATE | lib.rs (gospel text, counters, migration flags) |
//! | 3 | ANCHORS | gospel.rs (scripture, candid-encoded) |
//! | 4 | HISTORY | memories.rs (short-term turns, candid-encoded) |
//! | 5 | KG | knowledge_graph.rs (nodes, edges, adjacency) |
//! | 6 | EVENTS | events.rs (reminders, calendar) |
//! | 7 | SKILLS | skills.rs (registry, load queue) |
//! | 8 | WORKSTATIONS | workstations.rs (open state, usage) |
//! | 9 | SAFETY | safety.rs (rules, flags, account state, ADMIN_DB outbox) |
//! | 10 | MEMORY | memories.rs (rolling digest, promotion proposals) |

use ic_stable_structures::memory_manager::VirtualMemory;
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};

pub type Mem = VirtualMemory<DefaultMemoryImpl>;

/// Open a module's map on its own virtual memory. Call this once per map in a
/// `thread_local!`.
pub fn open(id: u8) -> StableBTreeMap<Vec<u8>, Vec<u8>, Mem> {
    StableBTreeMap::init(crate::memory(id))
}

pub fn get(map: &StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, key: &str) -> Option<String> {
    map.get(&key.as_bytes().to_vec())
        .and_then(|v| String::from_utf8(v).ok())
}

pub fn put(map: &mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, key: &str, value: &str) {
    map.insert(key.as_bytes().to_vec(), value.as_bytes().to_vec());
}

pub fn del(map: &mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, key: &str) {
    map.remove(&key.as_bytes().to_vec());
}

/// Lexicographic bounds for a string prefix: `[prefix, prefix+1)`.
/// Returns `(start, Some(end))`, or `(start, None)` when the prefix is all 0xFF
/// (impossible for the ASCII keys we use, handled anyway).
pub fn prefix_bounds(prefix: &str) -> (Vec<u8>, Option<Vec<u8>>) {
    let start = prefix.as_bytes().to_vec();
    let mut end = start.clone();
    while let Some(last) = end.pop() {
        if last < 0xFF {
            end.push(last + 1);
            return (start, Some(end));
        }
    }
    (start, None)
}

/// Every (key, value) under `prefix`, in key order.
pub fn scan(map: &StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, prefix: &str) -> Vec<(String, String)> {
    let (start, end) = prefix_bounds(prefix);
    let iter = match end {
        Some(end) => map.range(start..end),
        None => map.range(start..),
    };
    iter.filter_map(|(k, v)| {
        Some((
            String::from_utf8(k).ok()?,
            String::from_utf8(v).ok()?,
        ))
    })
    .collect()
}

pub fn count(map: &StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, prefix: &str) -> usize {
    let (start, end) = prefix_bounds(prefix);
    match end {
        Some(end) => map.range(start..end).count(),
        None => map.range(start..).count(),
    }
}

/// Monotonic id for `key`, starting at 1. One counter per collection.
pub fn next_id(map: &mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, counter_key: &str) -> u64 {
    let next = get(map, counter_key)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1);
    put(map, counter_key, &(next + 1).to_string());
    next
}

/// Read-modify-write a u64 counter.
pub fn bump(map: &mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, key: &str, by: u64) -> u64 {
    let now = get(map, key)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
        + by;
    put(map, key, &now.to_string());
    now
}

pub fn read_counter(map: &StableBTreeMap<Vec<u8>, Vec<u8>, Mem>, key: &str) -> u64 {
    get(map, key)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
}

/// Stable, readable id: lowercase, punctuation to dashes, collapsed.
pub fn slug(label: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in label.trim().to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out.chars().take(48).collect()
}

/// Trim a string to `max` characters on a word boundary when it can.
pub fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let head: String = s.chars().take(max.saturating_sub(1)).collect();
    match head.rfind(' ') {
        Some(i) if i > max / 2 => format!("{}…", &head[..i]),
        _ => format!("{head}…"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_bounds_are_half_open() {
        let (start, end) = prefix_bounds("kg:n:");
        assert_eq!(start, b"kg:n:".to_vec());
        assert_eq!(end.unwrap(), b"kg:n;".to_vec());
    }

    #[test]
    fn slugs_are_stable_and_readable() {
        assert_eq!(slug("Brent Waters"), "brent-waters");
        assert_eq!(slug("  Rescue  Desk!! "), "rescue-desk");
    }

    #[test]
    fn clip_keeps_short_strings() {
        assert_eq!(clip("hello", 10), "hello");
        let cut = clip("hello world again", 8);
        assert!(cut.chars().count() <= 8);
        assert!(cut.ends_with('…'));
    }
}
