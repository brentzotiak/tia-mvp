//! Module 10 — `events.rs`: reminders, calendar entries, scheduled openings.
//!
//! The one module that has to outlive a conversation: a reminder is a promise for
//! a future moment, and the canister has no timer of its own, so the store here is
//! the source of truth and the front end (or a heartbeat) fires what is due.
//!
//! Status: wired — stored in stable STATE, listed by `list_reminders`; firing is
//! the front end's, until a heartbeat task is added.
//!
//! Design entry point: `create_reminder` (§12 "Entry points").

use candid::CandidType;
use serde::{Deserialize as SerdeDeserialize, Serialize};

const PREFIX: &str = "ev:";
const COUNTER: &str = "ev:next";
const DAY_NS: u64 = 86_400_000_000_000;

#[derive(CandidType, Serialize, SerdeDeserialize, Clone, Debug)]
pub struct Reminder {
    pub id: u64,
    pub title: String,
    /// Nanoseconds since the epoch, IC time — the same clock the canister uses.
    pub at: u64,
    /// `once` | `daily` | `weekly` | `weekdays`
    pub recurrence: String,
    pub created_at: u64,
    pub done: bool,
}

fn key(id: u64) -> String {
    format!("{PREFIX}{id}")
}

fn next_id() -> u64 {
    let next = crate::state_get(COUNTER)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1);
    crate::state_put(COUNTER, &(next + 1).to_string());
    next
}

pub fn create(title: &str, at: u64, recurrence: &str) -> Result<Reminder, String> {
    if title.trim().is_empty() {
        return Err("A reminder needs a title".to_string());
    }
    let recurrence = match recurrence.trim().to_lowercase().as_str() {
        "" | "once" => "once",
        "daily" => "daily",
        "weekly" => "weekly",
        "weekdays" => "weekdays",
        other => return Err(format!("Unknown recurrence: {other}")),
    };
    let reminder = Reminder {
        id: next_id(),
        title: title.trim().to_string(),
        at,
        recurrence: recurrence.to_string(),
        created_at: crate::get_current_time(),
        done: false,
    };
    save(&reminder)?;
    Ok(reminder)
}

fn save(reminder: &Reminder) -> Result<(), String> {
    let json = serde_json::to_string(reminder).map_err(|e| format!("Encode error: {e}"))?;
    crate::state_put(&key(reminder.id), &json);
    Ok(())
}

pub fn list() -> Vec<Reminder> {
    let mut out: Vec<Reminder> = crate::state_scan(PREFIX)
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Reminder>(&v).ok())
        .filter(|r| r.id > 0)
        .collect();
    out.sort_by_key(|r| r.at);
    out
}

/// What has come due and has not been marked done — the list the front end
/// raises on next load.
pub fn due(now: u64) -> Vec<Reminder> {
    list()
        .into_iter()
        .filter(|r| !r.done && r.at <= now)
        .collect()
}

/// Mark one done. A recurring reminder rolls forward instead of closing.
pub fn complete(id: u64) -> Result<Reminder, String> {
    let mut reminder = list()
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| format!("No reminder #{id}"))?;
    match reminder.recurrence.as_str() {
        "daily" => reminder.at += DAY_NS,
        "weekdays" => {
            reminder.at += DAY_NS;
            // Skip to Monday when the next day lands on a weekend (Sat=6, Sun=0).
            let day = (reminder.at / DAY_NS) % 7;
            if day == 6 {
                reminder.at += 2 * DAY_NS;
            } else if day == 0 {
                reminder.at += DAY_NS;
            }
        }
        "weekly" => reminder.at += 7 * DAY_NS,
        _ => reminder.done = true,
    }
    save(&reminder)?;
    Ok(reminder)
}

/// Reminders belonging to the person who made them: titles are prefixed with the
/// caller by `create_for` when the front end needs per-user separation before
/// USER_DB exists.
pub fn create_for(principal_text: &str, title: &str, at: u64, recurrence: &str) -> Result<Reminder, String> {
    create(&format!("[{principal_text}] {title}"), at, recurrence)
}
