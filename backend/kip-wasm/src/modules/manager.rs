//! Module 1 — `manager.rs`: session handling for a request.
//!
//! Who is asking, what mode they are in, and what they are allowed to do. Every
//! other module reads its answer instead of calling `ic_cdk::caller()` itself, so
//! the whole pipeline has exactly one place where identity is resolved.
//!
//! Status: wired. Reads live user records (capabilities, lockout) and the admin
//! principal from stable memory.
//!
//! Design reference: `docs/ARCHITECTURE_FINAL_2026-12-13.md` §12.1 row 1;
//! `docs/archive/2025-specs/settings-ui-structure.txt` for the capability set.

use candid::{CandidType, Deserialize, Principal};

#[derive(CandidType, Deserialize, Clone, Debug, PartialEq)]
pub enum Mode {
    /// No user record yet — first contact from a principal Tia has not met.
    Guest,
    /// A registered user with a profile and capabilities.
    User,
    /// The deployer / admin principal.
    Admin,
}

impl Mode {
    pub fn label(&self) -> String {
        match self {
            Mode::Guest => "guest",
            Mode::User => "user",
            Mode::Admin => "admin",
        }
        .to_string()
    }
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct RequestContext {
    pub caller: Principal,
    pub mode: Mode,
    pub is_admin: bool,
    pub locked_out: bool,
    /// Capability names this caller may use this turn (subset of the five
    /// settings in `CapabilitySettings`).
    pub allowed: Vec<String>,
    pub gospel_version: String,
}

/// Resolve identity, mode and permissions once. `text` is accepted for the
/// future heuristics (a command that only an admin may issue), not used yet.
pub fn prepare(caller: Principal, _text: &str) -> RequestContext {
    let is_admin = crate::is_admin(caller);
    let locked_out = crate::is_user_locked_out(caller).unwrap_or(false);

    let mut allowed: Vec<String> = Vec::new();
    let mode = match crate::get_user(caller) {
        Ok(user) => {
            let c = &user.capabilities;
            if c.voice_input {
                allowed.push("voice_input".to_string());
            }
            if c.voice_output {
                allowed.push("voice_output".to_string());
            }
            if c.premium_voice {
                allowed.push("premium_voice".to_string());
            }
            if c.video_generation {
                allowed.push("video_generation".to_string());
            }
            if c.image_generation {
                allowed.push("image_generation".to_string());
            }
            if is_admin {
                Mode::Admin
            } else {
                Mode::User
            }
        }
        Err(_) => Mode::Guest,
    };

    RequestContext {
        caller,
        mode,
        is_admin,
        locked_out,
        allowed,
        gospel_version: crate::get_gospel_version(),
    }
}

/// Admin-only gate, expressed once so no module re-implements it.
pub fn require_admin(ctx: &RequestContext, action: &str) -> Result<(), String> {
    if ctx.is_admin {
        Ok(())
    } else {
        Err(format!(
            "{action} is an admin action — that gate is yours, not mine."
        ))
    }
}
