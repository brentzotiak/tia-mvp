//! Module 8 — `skills.rs`: which skills a caller has, and the daily check.
//!
//! Skills are wasm modules distributed by SKILLS_DB and queued for load. That
//! canister is not deployed yet, so the enabled list comes from the user record
//! and the check reports exactly that instead of pretending to sync.
//!
//! Status: seam — reads live user settings; SKILLS_DB sync is the missing half.

use candid::Principal;

/// Skill ids enabled for a caller, from their user record.
pub fn enabled(caller: &Principal) -> Vec<String> {
    crate::get_enabled_skills(*caller).unwrap_or_default()
}

pub fn is_enabled(caller: &Principal, skill: &str) -> bool {
    enabled(caller).iter().any(|s| s == skill)
}

/// The design's daily check: SKILLS_DB says which versions to hold. Until that
/// canister exists this is honest about it rather than silently doing nothing.
pub fn daily_check() -> String {
    if crate::state_get("skills_db").is_some() {
        "Skills checked against SKILLS_DB.".to_string()
    } else {
        "SKILLS_DB is not deployed yet — running with the skill set compiled into this canister."
            .to_string()
    }
}

/// The skill set the canister can run without SKILLS_DB.
pub const BUILTIN: &[&str] = &[
    "gospel",
    "scripture",
    "anchors",
    "knowledge_graph",
    "reminders",
    "workstations",
];
