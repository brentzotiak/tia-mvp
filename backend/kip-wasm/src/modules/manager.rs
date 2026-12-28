//! Module 1 — `manager.rs`: session handling for a request.
//!
//! Who is asking, what mode they are in, and what they are allowed to do. Every
//! other module reads its answer instead of calling `ic_cdk::caller()` itself, so
//! the whole pipeline has exactly one place where identity is resolved.
//!
//! Recovered and kept: `handle_request(user)` → `Session{user, active,
//! last_active}`, the 30-minute session timeout, and the capability set from the
//! settings UI spec. `prepare` is the per-turn read of that session; `touch`
//! writes the activity back, so an idle session expires the way the design says
//! and a live one never does.
//!
//! Status: wired — reads live user records (capabilities, lockout, timezone) and
//! the admin principal from stable memory.

use candid::{CandidType, Deserialize, Principal};

/// Session idle timeout, from the recovered module map ("auto-logout after 30
/// mins"). A request after that starts a fresh session window.
pub const SESSION_TIMEOUT_NS: u64 = 30 * 60 * 1_000_000_000;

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

    pub fn is_known(&self) -> bool {
        !matches!(self, Mode::Guest)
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
    /// The caller's profile timezone, for anything that reads a clock.
    pub timezone: String,
    /// The session this request landed in.
    pub session_started: u64,
    pub session_age_ns: u64,
    pub fresh_session: bool,
}

impl Default for RequestContext {
    fn default() -> Self {
        Self {
            caller: Principal::anonymous(),
            mode: Mode::Guest,
            is_admin: false,
            locked_out: false,
            allowed: Vec::new(),
            gospel_version: String::new(),
            timezone: "UTC".to_string(),
            session_started: 0,
            session_age_ns: 0,
            fresh_session: false,
        }
    }
}

/// Resolve identity, mode, permissions and the session in one read. `text` is
/// accepted for the future heuristics (a command only an admin may issue).
pub fn prepare(caller: Principal, _text: &str) -> RequestContext {
    let is_admin = crate::is_admin(caller);
    let locked_out = crate::modules::safety::check_if_flagged(&caller);

    let mut allowed: Vec<String> = Vec::new();
    let mut timezone = "UTC".to_string();
    let mode = match crate::load_user(caller) {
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
            if !user.profile.timezone.trim().is_empty() {
                timezone = user.profile.timezone.clone();
            }
            if is_admin {
                Mode::Admin
            } else {
                Mode::User
            }
        }
        Err(_) => Mode::Guest,
    };

    let now = crate::get_current_time();
    let (session_started, fresh_session) = touch_session(&caller, now);

    RequestContext {
        caller,
        mode,
        is_admin,
        locked_out,
        allowed,
        gospel_version: crate::get_gospel_version(),
        timezone,
        session_started,
        session_age_ns: now.saturating_sub(session_started),
        fresh_session,
    }
}

/// Start a session if there is none, or if the last one went idle past the
/// timeout; otherwise keep the one that is running. Sessions live in the
/// canister's SESSIONS map, so this is the deployed session record.
fn touch_session(caller: &Principal, now: u64) -> (u64, bool) {
    match crate::load_session(*caller) {
        Ok(mut session) => {
            if now.saturating_sub(session.last_activity) > SESSION_TIMEOUT_NS {
                session.session_start = now;
                session.active_conversation.clear();
                session.last_activity = now;
                let _ = crate::store_session(&session);
                (now, true)
            } else {
                session.last_activity = now;
                let _ = crate::store_session(&session);
                (session.session_start, false)
            }
        }
        Err(_) => {
            let session = crate::SessionData {
                user_principal: *caller,
                active_conversation: Vec::new(),
                temp_files: Vec::new(),
                session_start: now,
                last_activity: now,
            };
            let _ = crate::store_session(&session);
            (now, true)
        }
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

/// Capability gate, for anything that spends real money or makes media.
pub fn require_capability(ctx: &RequestContext, capability: &str) -> Result<(), String> {
    if ctx.allowed.iter().any(|c| c == capability) {
        Ok(())
    } else {
        Err(format!(
            "That needs the {} capability — turn it on in Settings and I'll do it. 💙",
            capability.replace('_', " ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_label_and_known() {
        assert_eq!(Mode::Guest.label(), "guest");
        assert!(!Mode::Guest.is_known());
        assert!(Mode::Admin.is_known());
    }

    #[test]
    fn session_timeout_is_thirty_minutes() {
        assert_eq!(SESSION_TIMEOUT_NS, 1_800_000_000_000);
    }
}
