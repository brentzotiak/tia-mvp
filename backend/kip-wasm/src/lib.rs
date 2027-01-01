use candid::{CandidType, Decode, Encode, Principal};
use ic_cdk::{query, update};
use ic_cdk_macros::{init, post_upgrade, pre_upgrade};
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

type Memory = VirtualMemory<DefaultMemoryImpl>;

// User Profile
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct UserProfile {
    pub name: String,
    pub email: Option<String>,
    pub timezone: String,
    pub use_case: String,
    pub created_at: u64,
}

// Capability Settings
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct CapabilitySettings {
    pub voice_input: bool,
    pub voice_output: bool,
    pub premium_voice: bool,
    pub video_generation: bool,
    pub image_generation: bool,
}

impl Default for CapabilitySettings {
    fn default() -> Self {
        Self {
            voice_input: true,
            voice_output: true,
            premium_voice: false,
            video_generation: false,
            image_generation: false,
        }
    }
}

// Integration
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Integration {
    pub service: String, // "gmail", "drive", "calendar", etc.
    pub enabled: bool,
    pub oauth_token: Option<String>,
    pub connected_at: u64,
}

// Violation Record
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Violation {
    pub timestamp: u64,
    pub violation_type: String,
    pub description: String,
    pub strike_count: u32,
}

// User Data Structure
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct User {
    pub user_principal: Principal,
    pub profile: UserProfile,
    pub token_balance: u64,
    pub skills_enabled: Vec<String>,
    pub capabilities: CapabilitySettings,
    pub integrations: Vec<Integration>,
    pub violation_log: Vec<Violation>,
    pub lockout_until: Option<u64>,
    pub is_admin: bool,
    pub tia_os_gospel: String,  // TIA OS Gospel stored at user creation
}

// Temporary Session Data
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct SessionData {
    pub user_principal: Principal,
    pub active_conversation: Vec<String>,
    pub temp_files: Vec<String>,
    pub session_start: u64,
    pub last_activity: u64,
}

// Memory Management
thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static USERS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static SESSIONS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static ADMIN_PRINCIPAL: RefCell<Option<Principal>> = RefCell::new(None);

    // Stable key/value state: gospel, zo_gospel, admin, next_anchor_id.
    // Kept in stable memory so an upgrade never loses the Gospel.
    static STATE: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    // Conversation history per principal (last N turns).
    static HISTORY: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))),
        )
    );
}

// Gospel sources — frozen source truth, compiled into the wasm.
const GOSPEL_TIA: &str = include_str!("../gospel/tia.md");
const GOSPEL_ZO: &str = include_str!("../gospel/zo.md");

// Helper functions
fn principal_to_bytes(principal: &Principal) -> Vec<u8> {
    principal.as_slice().to_vec()
}

/// One module's virtual memory, by the offset table in `modules/store.rs`.
fn memory(id: u8) -> Memory {
    MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(id)))
}

fn state_put(key: &str, value: &str) {
    STATE.with(|s| {
        s.borrow_mut()
            .insert(key.as_bytes().to_vec(), value.as_bytes().to_vec());
    });
}

fn state_get(key: &str) -> Option<String> {
    STATE.with(|s| {
        s.borrow()
            .get(&key.as_bytes().to_vec())
            .and_then(|v| String::from_utf8(v).ok())
    })
}

/// Every (key, value) in STATE whose key starts with `prefix`. Modules (the
/// knowledge graph, reminders) live in the same stable map, so they need a scan.
pub(crate) fn state_scan(prefix: &str) -> Vec<(String, String)> {
    STATE.with(|s| {
        s.borrow()
            .iter()
            .filter_map(|(k, v)| {
                let key = String::from_utf8(k).ok()?;
                if key.starts_with(prefix) {
                    Some((key, String::from_utf8(v).ok()?))
                } else {
                    None
                }
            })
            .collect()
    })
}

/// Brent's Internet Identity (anchor 1250475) is Tia's admin. `init` used to hand
/// admin to whoever installed the canister — the deploy identity — so the admin
/// paths never ran for the one human who owns her, and a reinstall would have
/// moved it again. The owner is a constant, and the deployer stays an admin so
/// the canister can still be operated.
const OWNER_PRINCIPAL: &str = "zc4vp-ebbsd-fw6om-45yug-sg77w-p5xb6-qxn36-tthyg-d57cy-nm6ht-6qe";

/// Every admin, from stable state, so an upgrade or a reinstall cannot lose one.
fn admin_principals() -> Vec<Principal> {
    let mut out: Vec<Principal> = Vec::new();
    if let Some(owner) = Principal::from_text(OWNER_PRINCIPAL).ok() {
        out.push(owner);
    }
    for text in state_get("admins").unwrap_or_default().split(',') {
        if let Ok(p) = Principal::from_text(text.trim()) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    // The single-admin key the first version wrote.
    if let Some(p) = state_get("admin").and_then(|t| Principal::from_text(t.trim()).ok()) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    if let Some(p) = ADMIN_PRINCIPAL.with(|ap| *ap.borrow()) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

fn is_admin_principal(p: Principal) -> bool {
    admin_principals().iter().any(|a| *a == p)
}

fn remember_admin(p: Principal) {
    let mut texts: Vec<String> = admin_principals().iter().map(|a| a.to_text()).collect();
    if !texts.iter().any(|t| t == &p.to_text()) {
        texts.push(p.to_text());
    }
    state_put("admins", &texts.join(","));
    ADMIN_PRINCIPAL.with(|ap| *ap.borrow_mut() = Some(p));
}

fn is_admin_caller() -> bool {
    is_admin_principal(ic_cdk::caller())
}

fn get_current_time() -> u64 {
    ic_cdk::api::time()
}

/// A clock that is also callable from unit tests (the IC's `time` import panics
/// off-canister). Production behaviour is unchanged.
pub(crate) fn now() -> u64 {
    if cfg!(test) {
        0
    } else {
        get_current_time()
    }
}

#[cfg(test)]
thread_local! {
    static TEST_CALLER: RefCell<Principal> = RefCell::new(Principal::anonymous());
}

/// The authenticated caller. Unit tests set this with `set_test_caller`; the
/// IC's `caller` import panics off-canister. Split with `cfg`, not `cfg!`, so
/// the wasm release build never names `TEST_CALLER`.
#[cfg(test)]
fn caller() -> Principal {
    TEST_CALLER.with(|c| *c.borrow())
}

#[cfg(not(test))]
fn caller() -> Principal {
    ic_cdk::caller()
}

#[cfg(test)]
fn set_test_caller(principal: Principal) {
    TEST_CALLER.with(|c| *c.borrow_mut() = principal);
}

const CALLER_MISMATCH: &str = "You can only act as the signed-in caller.";
const SIGN_IN_FIRST: &str = "Sign in first.";

/// The supplied principal is accepted only when it is the authenticated caller.
fn require_same_caller(supplied: Principal) -> Result<Principal, String> {
    let caller = caller();
    if supplied != caller {
        Err(CALLER_MISMATCH.to_string())
    } else {
        Ok(caller)
    }
}

/// User-record reads and token writes: signed-in caller only. Demo stays
/// anonymous and must not read or write an account.
fn require_signed_in_caller(supplied: Principal) -> Result<Principal, String> {
    let caller = require_same_caller(supplied)?;
    if caller == Principal::anonymous() {
        Err(SIGN_IN_FIRST.to_string())
    } else {
        Ok(caller)
    }
}

/// Replies that leave the canister are replica-observable. Strip secrets and
/// the private safety log even for the owner; `connect_app` already promises
/// the token is never returned.
fn query_user_view(mut user: User) -> User {
    for integration in &mut user.integrations {
        integration.oauth_token = None;
    }
    user.violation_log.clear();
    user
}

fn refused_process_result(reason: &str) -> modules::ProcessResult {
    modules::ProcessResult {
        reply: reason.to_string(),
        intent: "refused".to_string(),
        mode: "guest".to_string(),
        strategy: String::new(),
        tier: String::new(),
        confidence: 100,
        handler: "manager".to_string(),
        gospel_version: String::new(),
        context_chars: 0,
        trace: vec!["manager:caller_mismatch".to_string()],
        flags: vec!["caller:mismatch".to_string()],
        coherence: true,
        ui_command: None,
    }
}

/// Monotonic instruction counter — one half of the phrase-picker's seed.
fn instruction_counter() -> u64 {
    ic_cdk::api::instruction_counter()
}

/// A caller may write scripture if they are a known user or the admin. Expressed
/// once, here, so the anchor paths cannot drift apart.
fn require_known_or_admin() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    let known = USERS.with(|u| u.borrow().contains_key(&principal_to_bytes(&caller)));
    if known || is_admin_caller() {
        Ok(caller)
    } else {
        Err("Only users can add anchors".to_string())
    }
}

// Initialize canister
#[init]
fn init() {
    // Brent owns the admin, not whoever installs the canister; the installer is
    // added beside him so the deploy identity can still operate it.
    let deployer = ic_cdk::caller();
    ADMIN_PRINCIPAL.with(|ap| {
        *ap.borrow_mut() = Some(deployer);
    });
    state_put("admin", &deployer.to_text());
    if let Ok(owner) = Principal::from_text(OWNER_PRINCIPAL) {
        remember_admin(owner);
    }

    // Frozen Gospel: Tia's operational specs + Zo's reference teachings.
    state_put("gospel", GOSPEL_TIA);
    state_put("zo_gospel", GOSPEL_ZO);
    state_put("gospel_version", "2.0");
    state_put("next_anchor_id", "1");
}

// User Management
#[update]
fn create_user(profile: UserProfile) -> Result<User, String> {
    let caller = caller();
    if caller == Principal::anonymous() {
        return Err(SIGN_IN_FIRST.to_string());
    }
    let caller_bytes = principal_to_bytes(&caller);

    // Check if user already exists
    let exists = USERS.with(|users| users.borrow().contains_key(&caller_bytes));
    if exists {
        return Err("User already exists".to_string());
    }

    // The first account ever created is the owner's: whoever signs in first on a
    // fresh canister is the only person who can be. This is what makes a lost or
    // replaced Internet Identity recoverable without anyone editing code — the
    // privileged slot follows the first real sign-in, not a hex string.
    let first_account = USERS.with(|users| users.borrow().is_empty());
    let is_admin = first_account || is_admin_principal(caller);

    // Get TIA Gospel and store in user's record
    let gospel = state_get("gospel").unwrap_or_default();

    let user = User {
        user_principal: caller,
        profile,
        token_balance: 0,
        skills_enabled: vec![],
        capabilities: CapabilitySettings::default(),
        integrations: vec![],
        violation_log: vec![],
        lockout_until: None,
        is_admin,
        tia_os_gospel: gospel,  // Store Gospel at user creation
    };

    if first_account {
        remember_admin(caller);
    }

    let encoded = Encode!(&user).map_err(|e| format!("Encoding error: {}", e))?;

    USERS.with(|users| {
        users.borrow_mut().insert(caller_bytes, encoded);
    });

    Ok(query_user_view(user))
}

/// Internal read of the stored record. The public query binds to the caller
/// and returns `query_user_view`; the pipeline still needs capabilities,
/// lockout, and the real skill list.
pub(crate) fn load_user(principal: Principal) -> Result<User, String> {
    let principal_bytes = principal_to_bytes(&principal);

    USERS.with(|users| {
        let users_ref = users.borrow();
        match users_ref.get(&principal_bytes) {
            Some(encoded) => {
                Decode!(&encoded, User).map_err(|e| format!("Decoding error: {}", e))
            }
            None => Err("User not found".to_string()),
        }
    })
}

#[query]
fn get_user(principal: Principal) -> Result<User, String> {
    let caller = require_signed_in_caller(principal)?;
    Ok(query_user_view(load_user(caller)?))
}

#[update]
fn update_profile(profile: UserProfile) -> Result<User, String> {
    let caller = caller();
    if caller == Principal::anonymous() {
        return Err(SIGN_IN_FIRST.to_string());
    }
    let caller_bytes = principal_to_bytes(&caller);

    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();

        match users_ref.get(&caller_bytes) {
            Some(encoded) => {
                let mut user = Decode!(&encoded, User)
                    .map_err(|e| format!("Decoding error: {}", e))?;

                user.profile = profile;

                let new_encoded = Encode!(&user)
                    .map_err(|e| format!("Encoding error: {}", e))?;

                users_ref.insert(caller_bytes, new_encoded);
                Ok(query_user_view(user))
            }
            None => Err("User not found".to_string()),
        }
    })
}

// Token Management
#[update]
fn add_tokens(principal: Principal, amount: u64) -> Result<u64, String> {
    let principal = require_signed_in_caller(principal)?;
    let principal_bytes = principal_to_bytes(&principal);

    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();

        match users_ref.get(&principal_bytes) {
            Some(encoded) => {
                let mut user = Decode!(&encoded, User)
                    .map_err(|e| format!("Decoding error: {}", e))?;

                user.token_balance += amount;

                let new_encoded = Encode!(&user)
                    .map_err(|e| format!("Encoding error: {}", e))?;

                users_ref.insert(principal_bytes, new_encoded);
                Ok(user.token_balance)
            }
            None => Err("User not found".to_string()),
        }
    })
}

#[update]
fn deduct_tokens(principal: Principal, amount: u64) -> Result<u64, String> {
    let principal = require_signed_in_caller(principal)?;
    let principal_bytes = principal_to_bytes(&principal);

    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();

        match users_ref.get(&principal_bytes) {
            Some(encoded) => {
                let mut user = Decode!(&encoded, User)
                    .map_err(|e| format!("Decoding error: {}", e))?;

                if user.token_balance < amount {
                    return Err("Insufficient token balance".to_string());
                }

                user.token_balance -= amount;

                let new_encoded = Encode!(&user)
                    .map_err(|e| format!("Encoding error: {}", e))?;

                users_ref.insert(principal_bytes, new_encoded);
                Ok(user.token_balance)
            }
            None => Err("User not found".to_string()),
        }
    })
}

#[query]
fn get_token_balance(principal: Principal) -> Result<u64, String> {
    let caller = require_signed_in_caller(principal)?;
    let user = load_user(caller)?;
    Ok(user.token_balance)
}

// Skills Management
#[update]
fn toggle_skill(skill_id: String) -> Result<Vec<String>, String> {
    let caller = ic_cdk::caller();
    let caller_bytes = principal_to_bytes(&caller);

    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();

        match users_ref.get(&caller_bytes) {
            Some(encoded) => {
                let mut user = Decode!(&encoded, User)
                    .map_err(|e| format!("Decoding error: {}", e))?;

                if user.skills_enabled.contains(&skill_id) {
                    user.skills_enabled.retain(|s| s != &skill_id);
                } else {
                    user.skills_enabled.push(skill_id);
                }

                let new_encoded = Encode!(&user)
                    .map_err(|e| format!("Encoding error: {}", e))?;

                users_ref.insert(caller_bytes, new_encoded);
                Ok(user.skills_enabled)
            }
            None => Err("User not found".to_string()),
        }
    })
}

/// Replace a user's enabled-skill list. The settings UI and `skills.rs` both
/// write through here, so there is one source of truth for what is on.
fn set_enabled_skills(principal: Principal, skills: Vec<String>) -> Result<(), String> {
    let principal_bytes = principal_to_bytes(&principal);
    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();
        match users_ref.get(&principal_bytes) {
            Some(encoded) => {
                let mut user =
                    Decode!(&encoded, User).map_err(|e| format!("Decoding error: {}", e))?;
                user.skills_enabled = skills;
                let new_encoded =
                    Encode!(&user).map_err(|e| format!("Encoding error: {}", e))?;
                users_ref.insert(principal_bytes, new_encoded);
                Ok(())
            }
            None => Err("User not found".to_string()),
        }
    })
}

#[query]
fn get_enabled_skills(principal: Principal) -> Result<Vec<String>, String> {
    let caller = require_signed_in_caller(principal)?;
    let user = load_user(caller)?;
    Ok(user.skills_enabled)
}

// Capabilities Management
#[update]
fn update_capabilities(capabilities: CapabilitySettings) -> Result<CapabilitySettings, String> {
    let caller = ic_cdk::caller();
    let caller_bytes = principal_to_bytes(&caller);

    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();

        match users_ref.get(&caller_bytes) {
            Some(encoded) => {
                let mut user = Decode!(&encoded, User)
                    .map_err(|e| format!("Decoding error: {}", e))?;

                user.capabilities = capabilities.clone();

                let new_encoded = Encode!(&user)
                    .map_err(|e| format!("Encoding error: {}", e))?;

                users_ref.insert(caller_bytes, new_encoded);
                Ok(capabilities)
            }
            None => Err("User not found".to_string()),
        }
    })
}

// Violation Management
#[update]
fn add_violation(
    principal: Principal,
    violation_type: String,
    description: String,
) -> Result<u32, String> {
    let caller = require_signed_in_caller(principal)?;
    append_violation(&caller, &violation_type, &description)
}

/// The user-record half of a flag, reachable from `safety::record_flag`, so one
/// flag updates both the module ledger and the settings UI's violation log.
fn append_violation(
    principal: &Principal,
    violation_type: &str,
    description: &str,
) -> Result<u32, String> {
    let principal_bytes = principal_to_bytes(principal);
    let violation_type = violation_type.to_string();
    let description = description.to_string();

    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();

        match users_ref.get(&principal_bytes) {
            Some(encoded) => {
                let mut user = Decode!(&encoded, User)
                    .map_err(|e| format!("Decoding error: {}", e))?;

                let strike_count = user.violation_log.len() as u32 + 1;

                let violation = Violation {
                    timestamp: get_current_time(),
                    violation_type,
                    description,
                    strike_count,
                };

                user.violation_log.push(violation);

                // Calculate lockout time based on strike count
                let lockout_duration = match strike_count {
                    1 => 0,                    // Warning only
                    2 => 5 * 60 * 1_000_000_000,      // 5 minutes
                    3 => 30 * 60 * 1_000_000_000,     // 30 minutes
                    4 => 24 * 60 * 60 * 1_000_000_000, // 24 hours
                    _ => 48 * 60 * 60 * 1_000_000_000, // 48 hours
                };

                if lockout_duration > 0 {
                    user.lockout_until = Some(get_current_time() + lockout_duration);
                }

                let new_encoded = Encode!(&user)
                    .map_err(|e| format!("Encoding error: {}", e))?;

                users_ref.insert(principal_bytes, new_encoded);
                Ok(strike_count)
            }
            None => Err("User not found".to_string()),
        }
    })
}

#[query]
fn is_user_locked_out(principal: Principal) -> Result<bool, String> {
    let caller = require_signed_in_caller(principal)?;
    let user = load_user(caller)?;

    match user.lockout_until {
        Some(lockout_time) => Ok(get_current_time() < lockout_time),
        None => Ok(false),
    }
}

// Session Management
#[update]
fn start_session() -> Result<SessionData, String> {
    let caller = ic_cdk::caller();
    let caller_bytes = principal_to_bytes(&caller);

    let session = SessionData {
        user_principal: caller,
        active_conversation: vec![],
        temp_files: vec![],
        session_start: get_current_time(),
        last_activity: get_current_time(),
    };

    let encoded = Encode!(&session).map_err(|e| format!("Encoding error: {}", e))?;

    SESSIONS.with(|sessions| {
        sessions.borrow_mut().insert(caller_bytes, encoded);
    });

    Ok(session)
}

/// Write a session record back. Used by `modules::manager` to keep the idle
/// timeout honest on every request.
fn store_session(session: &SessionData) -> Result<(), String> {
    let encoded = Encode!(session).map_err(|e| format!("Encoding error: {}", e))?;
    SESSIONS.with(|sessions| {
        sessions
            .borrow_mut()
            .insert(principal_to_bytes(&session.user_principal), encoded);
    });
    Ok(())
}

#[update]
fn end_session() -> Result<(), String> {
    let caller = ic_cdk::caller();
    let caller_bytes = principal_to_bytes(&caller);

    SESSIONS.with(|sessions| {
        sessions.borrow_mut().remove(&caller_bytes);
    });

    Ok(())
}

/// Internal session read for the pipeline. The public query binds to the caller.
pub(crate) fn load_session(principal: Principal) -> Result<SessionData, String> {
    let principal_bytes = principal_to_bytes(&principal);

    SESSIONS.with(|sessions| {
        let sessions_ref = sessions.borrow();
        match sessions_ref.get(&principal_bytes) {
            Some(encoded) => {
                Decode!(&encoded, SessionData).map_err(|e| format!("Decoding error: {}", e))
            }
            None => Err("Session not found".to_string()),
        }
    })
}

#[query]
fn get_session(principal: Principal) -> Result<SessionData, String> {
    let caller = require_signed_in_caller(principal)?;
    load_session(caller)
}

// Admin Functions
#[query]
fn is_admin(principal: Principal) -> bool {
    is_admin_principal(principal)
}

/// Admin only: who is on this canister, oldest first. Needed when an Internet
/// Identity is replaced — the principal on the chain is the only name it knows.
#[query]
fn list_users() -> Result<Vec<(String, String, u64)>, String> {
    if !is_admin_caller() {
        return Err("Only an admin can list users".to_string());
    }
    let mut out: Vec<(String, String, u64)> = Vec::new();
    USERS.with(|users| {
        for (_, encoded) in users.borrow().iter() {
            if let Ok(user) = Decode!(&encoded, User) {
                out.push((
                    user.user_principal.to_text(),
                    user.profile.name.clone(),
                    user.profile.created_at,
                ));
            }
        }
    });
    out.sort_by_key(|(_, _, created)| *created);
    Ok(out)
}

/// Admin only: add another admin (a second device's II, a partner).
#[update]
fn add_admin(principal: Principal) -> Result<(), String> {
    if !is_admin_caller() {
        return Err("Only an admin can add an admin".to_string());
    }
    remember_admin(principal);
    Ok(())
}

/// Anyone signed in can read the admin list's size, never its members: it tells
/// the app whether to show the admin surfaces without exposing principals.
#[query]
fn admin_count() -> u64 {
    admin_principals().len() as u64
}

#[query]
fn get_user_count() -> u64 {
    USERS.with(|users| users.borrow().len())
}

// Gospel Functions
#[query]
fn get_gospel() -> String {
    state_get("gospel").unwrap_or_default()
}

#[query]
fn get_zo_gospel() -> String {
    state_get("zo_gospel").unwrap_or_default()
}

#[query]
fn get_gospel_version() -> String {
    state_get("gospel_version").unwrap_or_else(|| "0".to_string())
}

#[update]
fn update_gospel(new_gospel: String) -> Result<String, String> {
    if !is_admin_caller() {
        return Err("Only admin can update Gospel".to_string());
    }
    state_put("gospel", &new_gospel);
    state_put("gospel_version", &format!("{}", get_current_time()));
    Ok("Gospel updated successfully".to_string())
}

// ---------------------------------------------------------------------------
// Scripture: the anchor training system.
//
// Every anchor is a real-world data point: pattern -> correction -> result ->
// the instance it came from. The store and every write path live in
// `modules::gospel` now — scripture surfaces there instead of at the crate root
// — and these functions are the canister's endpoints over it.
// ---------------------------------------------------------------------------

pub use modules::gospel::Anchor;

#[update]
fn add_anchor(
    tier: String,
    title: String,
    pattern: String,
    correction: String,
    result: String,
    example: String,
) -> Result<u64, String> {
    modules::gospel::add_anchor(modules::gospel::AnchorFields {
        tier,
        title,
        pattern,
        correction,
        result,
        example,
    })
}

#[query]
fn list_anchors(status: Option<String>) -> Vec<Anchor> {
    let mut anchors = modules::gospel::all_anchors();
    if let Some(wanted) = status {
        anchors.retain(|a| a.status == wanted);
    }
    anchors.sort_by_key(|a| a.id);
    anchors
}

#[query]
fn get_anchor(id: u64) -> Option<Anchor> {
    modules::gospel::load_anchor(id)
}

#[update]
fn update_anchor(
    id: u64,
    tier: String,
    title: String,
    pattern: String,
    correction: String,
    result: String,
    example: String,
) -> Result<Anchor, String> {
    modules::gospel::update_anchor(
        id,
        modules::gospel::AnchorFields {
            tier,
            title,
            pattern,
            correction,
            result,
            example,
        },
    )
}

#[update]
fn delete_anchor(id: u64) -> Result<(), String> {
    modules::gospel::delete_anchor(id)
}

#[update]
fn promote_anchor(id: u64) -> Result<Anchor, String> {
    modules::gospel::promote(id, is_admin_caller())
}

#[query]
fn get_scripture() -> String {
    modules::gospel::scripture_for_context()
}

// The full context a brain needs: frozen Gospel, Zo's reference, live scripture.
#[query]
fn get_full_context() -> String {
    format!(
        "{}\n\n{}\n\n{}",
        state_get("gospel").unwrap_or_default(),
        modules::gospel::scripture_for_context(),
        state_get("zo_gospel").unwrap_or_default()
    )
}

// ---------------------------------------------------------------------------
// The ten-module brain — design entry points from ARCHITECTURE_FINAL §12.
//
// `process_message` runs the whole pipeline (manager -> safety gate ->
// orchestrator -> intelligence -> owning module -> safety -> memories) and
// returns the reply with its trace. `send_message` is the front end's method and
// goes through the same pipeline, so the live app speaks the ten modules rather
// than the old single-file rule layer.
// ---------------------------------------------------------------------------

mod modules;

/// The three storage canisters' client (§12.2): USER_DB, ADMIN_DB, SKILLS_DB.
pub mod db;

#[update]
async fn process_message(principal: Principal, text: String) -> modules::ProcessResult {
    // Demo chat stays on the anonymous caller. A supplied principal that is
    // not the caller is refused, so one identity cannot run another's turn.
    match require_same_caller(principal) {
        Ok(caller) => modules::process(caller, &text).await,
        Err(reason) => refused_process_result(&reason),
    }
}

// --- knowledge graph -------------------------------------------------------

#[update]
fn kg_upsert(kind: String, label: String) -> Result<String, String> {
    modules::knowledge_graph::upsert(&kind, &label)
}

#[query]
fn kg_query(kml: String) -> Option<String> {
    // A single id keeps the original behaviour; anything else is a KML query or
    // a search, and all three return readable text.
    if let Some(desc) = modules::knowledge_graph::describe(&kml) {
        return Some(desc);
    }
    let rows = modules::knowledge_graph::query(&kml);
    if rows.is_empty() {
        None
    } else {
        Some(rows.join("\n"))
    }
}

#[update]
fn kg_link(from: String, relation: String, to: String) -> Result<String, String> {
    modules::knowledge_graph::link(&from, &relation, &to)
}

#[query]
fn kg_neighbours(id: String) -> Vec<String> {
    modules::knowledge_graph::neighbours(&id)
}

#[query]
fn kg_search(query: String) -> Vec<String> {
    modules::knowledge_graph::search(&query)
        .into_iter()
        .map(|n| format!("{}:{}", n.id, n.label))
        .collect()
}

#[query]
fn kg_stats() -> (u64, u64) {
    (
        modules::knowledge_graph::count() as u64,
        modules::knowledge_graph::edge_count() as u64,
    )
}

// --- events ----------------------------------------------------------------

#[update]
fn create_reminder(
    title: String,
    at: u64,
    recurrence: String,
) -> Result<modules::events::Reminder, String> {
    modules::events::create_for(&ic_cdk::caller().to_text(), &title, at, &recurrence)
}

#[query]
fn list_reminders() -> Vec<modules::events::Reminder> {
    modules::events::list_all()
}

#[query]
fn my_reminders() -> Vec<modules::events::Reminder> {
    modules::events::list_for(&ic_cdk::caller().to_text())
}

#[query]
fn due_reminders() -> Vec<modules::events::Reminder> {
    modules::events::due(get_current_time())
}

#[update]
fn complete_reminder(id: u64) -> Result<modules::events::Reminder, String> {
    modules::events::complete(id)
}

#[update]
fn cancel_reminder(id: u64) -> Result<(), String> {
    modules::events::cancel(id)
}

#[update]
fn create_event(
    title: String,
    start: u64,
    end: u64,
    location: String,
    notes: String,
) -> Result<modules::events::CalendarEvent, String> {
    modules::events::create_event(
        &ic_cdk::caller().to_text(),
        &title,
        start,
        end,
        &location,
        &notes,
    )
}

#[query]
fn my_events() -> Vec<modules::events::CalendarEvent> {
    modules::events::events_for(&ic_cdk::caller().to_text())
}

// --- workstations ----------------------------------------------------------

#[update]
fn open_workstation(name: String) -> Result<modules::workstations::OpenState, String> {
    let ctx = modules::manager::prepare(ic_cdk::caller(), "");
    let id = modules::workstations::Workstation::from_id(&name)
        .map(|w| w.id().to_string())
        .or_else(|| modules::workstations::cues_for(&name))
        .ok_or_else(|| format!("No workstation called {name}"))?;
    modules::workstations::open_for(&ctx, &id, &name)
}

#[query]
fn active_workstation() -> Option<modules::workstations::OpenState> {
    modules::workstations::active(&ic_cdk::caller().to_text())
}

#[query]
fn workstation_catalog() -> Vec<modules::workstations::WorkstationInfo> {
    modules::workstations::catalog()
}

/// The Music Studio's saved rack: JSON `{chain, presets, song, updated_at}`. Always
/// valid — an account with no rack gets an empty one rather than an error.
#[query]
fn vst_load() -> String {
    modules::workstations::vst_state(&ic_cdk::caller().to_text()).to_string()
}

/// Save the rack the tab is showing. The canister validates every node (known
/// effect, clamped params) and returns the document the tab should adopt.
#[update]
fn vst_save(state: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in before saving the rack.".to_string());
    }
    modules::workstations::save_vst(&caller.to_text(), &state)
}

/// One rack command (`vst:add:reverb:40`) from the tab's own buttons, so a param
/// change made by hand and one made by message go through the same validation.
#[update]
fn vst_command(command: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in before changing the rack.".to_string());
    }
    modules::workstations::apply_command(&caller.to_text(), &command)
}

/// The beat patch waiting for the Music Studio: `{"command":…,"at":…}`, or none.
/// Parsing happens here (`modules/beat.rs`); the pattern, the voices and the
/// numbers behind each adjective are applied and saved by the tab, because that
/// is where WebAudio is. `at` lets the tab tell a new patch from one it has
/// already applied.
#[query]
fn beat_pending() -> Option<String> {
    modules::beat::pending(&ic_cdk::caller().to_text())
}

/// A beat sentence from the tab's own controls — the same parser a chat message
/// goes through, so "more filthy" means exactly one thing however it arrives.
#[update]
fn beat_command(text: String) -> Result<Option<String>, String> {
    let caller = ic_cdk::caller();
    if text.trim().is_empty() {
        return Ok(None);
    }
    modules::beat::apply_text(&caller.to_text(), &text)
}

/// How a sentence parses, for the audit view and for QA: the patch command, or
/// "not a beat patch". Reads nothing and changes nothing.
#[query]
fn beat_explain(text: String) -> String {
    modules::beat::explain(&text)
}

// --- Notes (Software Center #6) --------------------------------------------

#[query]
fn notes_list() -> Vec<modules::workstations::Note> {
    modules::workstations::notes(&ic_cdk::caller().to_text())
}

#[update]
fn note_save(id: String, title: String, body: String) -> Result<modules::workstations::Note, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in before writing a note.".to_string());
    }
    modules::workstations::save_note(&caller.to_text(), &id, &title, &body)
}

#[update]
fn note_delete(id: String) -> Result<(), String> {
    modules::workstations::delete_note(&ic_cdk::caller().to_text(), &id)
}

// --- Game Station ----------------------------------------------------------

/// Tia's line for a board game event (`chess`, `move`), in her voice, from the
/// same table the chat games use.
#[query]
fn game_line(kind: String, situation: String) -> String {
    modules::games::line(&kind, &situation)
}

/// The saved board position for this account, if there is one.
#[query]
fn game_load() -> Option<String> {
    modules::games::load_position(&ic_cdk::caller().to_text())
}

/// Persist a board position (chess or checkers) so a reload does not lose it.
#[update]
fn game_save(kind: String, state: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in before saving a game.".to_string());
    }
    modules::games::save_position(&caller.to_text(), &kind, &state)
}

/// Count a finished game: win, loss or draw.
#[update]
fn game_record_result(kind: String, result: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in first.".to_string());
    }
    modules::games::record_result(&caller.to_text(), &kind, &result)
}

/// The counters the Game Station shows ("12 games, 5 won"): a JSON object.
#[query]
fn game_stats() -> String {
    modules::games::stats(&ic_cdk::caller().to_text())
}

/// The chat game in progress for this account: `[kind, step]`.
#[query]
fn game_in_progress() -> Option<Vec<String>> {
    modules::games::in_progress(&ic_cdk::caller().to_text())
        .map(|(kind, step)| vec![kind, step.to_string()])
}

// --- Files (the Files tab) -------------------------------------------------

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct FileListing {
    pub files: Vec<modules::files::FileInfo>,
    pub bytes_used: u64,
    pub bytes_limit: u64,
}

#[query]
fn files_list() -> FileListing {
    let principal = ic_cdk::caller().to_text();
    FileListing {
        files: modules::files::list(&principal),
        bytes_used: modules::files::bytes_used(&principal),
        bytes_limit: modules::files::MAX_TOTAL_BYTES as u64,
    }
}

#[update]
async fn upload_file(name: String, content_type: String, bytes: Vec<u8>) -> Result<modules::files::FileInfo, String> {
    let caller = ic_cdk::caller();
    let Some(store) = db::file_storage() else {
        return modules::files::upload(caller, &name, &content_type, bytes);
    };
    let info = modules::files::stage(caller, &name, &content_type, bytes.len())?;
    let owner = caller.to_text();
    db::file_put(
        store,
        owner.clone(),
        info.id.clone(),
        info.name.clone(),
        info.content_type.clone(),
        bytes,
    )
    .await?;
    modules::files::commit(&owner, &info)?;
    Ok(info)
}

#[query]
fn read_file(id: String) -> Option<Vec<u8>> {
    modules::files::read(&ic_cdk::caller().to_text(), &id)
}

/// Bytes that live in file storage. Files still in this canister are read with
/// `read_file`, which stays a query.
#[update]
async fn read_stored_file(id: String) -> Result<Vec<u8>, String> {
    let owner = ic_cdk::caller().to_text();
    if let Some(bytes) = modules::files::read(&owner, &id) {
        return Ok(bytes);
    }
    let info = modules::files::info(&owner, &id)
        .ok_or_else(|| "I do not have a file with that id.".to_string())?;
    let store = db::file_storage().ok_or_else(|| "File storage is not set.".to_string())?;
    db::file_get(store, owner, info.id).await
}

#[update]
async fn delete_file(id: String) -> Result<(), String> {
    let owner = ic_cdk::caller().to_text();
    let remote = modules::files::info(&owner, &id)
        .map(|info| info.stored_in == "file storage")
        .unwrap_or(false);
    if remote {
        if let Some(store) = db::file_storage() {
            db::file_delete(store, owner.clone(), id.clone()).await?;
        }
    }
    modules::files::remove(&owner, &id)
}

// --- skills ----------------------------------------------------------------

#[query]
fn skills_registry() -> Vec<modules::skills::Skill> {
    modules::skills::registry()
}

#[update]
fn enable_skill(id: String) -> Result<Vec<String>, String> {
    modules::skills::enable(&ic_cdk::caller(), &id)
}

#[update]
fn disable_skill(id: String) -> Result<Vec<String>, String> {
    modules::skills::disable(&ic_cdk::caller(), &id)
}

/// The design's daily check against SKILLS_DB, run as an update: asks for the
/// Gospel manifest and the registry, pushes up whatever the KIP carries that
/// SKILLS_DB does not, and caches the answer so `skills_check` (a query) and the
/// skills intent can show it without spending a call.
#[update]
async fn skills_sync() -> Result<String, String> {
    let target = match db::skills_db() {
        Some(p) => p,
        None => return Err(format!("{} is not deployed — no canister id.", modules::skills::SKILLS_DB_SEAM)),
    };
    let remote = match db::registry(target).await {
        Ok(r) => r,
        Err(reason) => {
            return Err(format!(
                "{} could not be reached ({reason}) — the local registry is unchanged.",
                modules::skills::SKILLS_DB_SEAM
            ))
        }
    };

    // Push up anything SKILLS_DB does not already hold.
    let mut pushed = 0usize;
    for (id, name, description, version, kind, requires, body) in modules::skills::downloadable() {
        let known = remote.skills.iter().any(|s| s.starts_with(&format!("{id} ")));
        if known {
            continue;
        }
        let row = db::SkillVersion {
            id: id.clone(),
            name,
            description,
            version,
            kind,
            source: body,
            requires,
            author: ic_cdk::caller().to_text(),
            at: get_current_time(),
            published: true,
        };
        if db::register_skill(target, row).await.is_ok() {
            pushed += 1;
        }
    }

    // And publish the Gospel version this KIP is running, if SKILLS_DB's is older.
    let local_version = get_gospel_version();
    let gospel_note = match remote.gospel.as_ref() {
        Some(g) if g.version == local_version => format!("Gospel v{} is the published version", g.version),
        Some(g) => match db::publish_gospel(
            target,
            local_version.clone(),
            state_get("gospel_version").unwrap_or_default(),
            "published by the KIP's daily check".to_string(),
        )
        .await
        {
            Ok(()) => format!("published Gospel v{local_version}, SKILLS_DB had v{}", g.version),
            Err(e) => format!("could not publish Gospel v{local_version}: {e}"),
        },
        None => match db::publish_gospel(
            target,
            local_version.clone(),
            state_get("gospel_version").unwrap_or_default(),
            "published by the KIP's daily check".to_string(),
        )
        .await
        {
            Ok(()) => format!("published Gospel v{local_version} as the first version"),
            Err(e) => format!("could not publish Gospel v{local_version}: {e}"),
        },
    };

    let summary = format!(
        "SKILLS_DB checked at {}: {} skill(s) in the registry, {pushed} pushed up from this KIP, {gospel_note}.",
        get_current_time(),
        remote.total + pushed as u64
    );
    state_put("skills_db_check", &summary);
    state_put("skills_db_check_at", &get_current_time().to_string());
    Ok(summary)
}

#[query]
fn skills_check() -> String {
    modules::skills::daily_check()
}

#[query]
fn db_ids() -> (Option<String>, Option<String>, Option<String>, Option<String>, Option<String>) {
    (
        db::user_db().map(|p| p.to_text()),
        db::admin_db().map(|p| p.to_text()),
        db::skills_db().map(|p| p.to_text()),
        db::file_storage().map(|p| p.to_text()),
        db::api_proxy().map(|p| p.to_text()),
    )
}

/// Re-point the storage canisters without a rebuild. Admin only.
/// Order: user archive, admin, skills (admin again), file storage, API proxy.
#[update]
fn set_db_ids(
    user_db: Option<String>,
    admin_db: Option<String>,
    skills_db: Option<String>,
    file_storage: Option<String>,
    api_proxy: Option<String>,
) -> Result<String, String> {
    if !is_admin_caller() {
        return Err("Only admin can set the storage canister ids".to_string());
    }
    for (key, value) in [
        ("user_db", user_db),
        ("admin_db", admin_db),
        ("skills_db", skills_db),
        ("file_storage", file_storage),
        ("api_proxy", api_proxy),
    ] {
        if let Some(v) = value {
            if Principal::from_text(v.trim()).is_err() {
                return Err(format!("{key} is not a principal: {v}"));
            }
            state_put(key, v.trim());
        }
    }
    Ok("storage canister ids updated".to_string())
}

#[query]
fn proxy_status() -> String {
    match db::api_proxy() {
        Some(p) => format!("API proxy is {p}. Ordinary chat does not call it."),
        None => "API proxy is not set.".to_string(),
    }
}

#[update]
async fn proxy_ping() -> Result<String, String> {
    let proxy = db::api_proxy().ok_or_else(|| "API proxy is not set.".to_string())?;
    db::proxy_ping(proxy).await
}

/// An explicit model turn. `send_message` does not call this.
#[update]
async fn ask_model(prompt: String) -> Result<String, String> {
    if !is_admin_caller() {
        return Err("Only admin can send a turn to the model.".to_string());
    }
    let proxy = db::api_proxy().ok_or_else(|| "API proxy is not set.".to_string())?;
    db::proxy_complete(proxy, String::new(), prompt).await
}

// --- the brain seam (task #24) ---------------------------------------------

/// The current model provider configuration and this caller's spend today
/// against the visible ceiling. Never returns the key — only whether one is set.
#[query]
fn brain_status() -> modules::brain::BrainStatus {
    modules::brain::status(&ic_cdk::caller())
}

/// Configure the model provider (admin only): provider, base URL, model name,
/// API key, per-call token cap, per-user daily token ceiling, timeout and the
/// optional Ty canister. `api_key: Some("")` clears the key; `None` keeps it.
#[update]
fn set_brain_config(
    provider: String,
    base_url: String,
    model: String,
    api_key: Option<String>,
    max_tokens: Option<u32>,
    daily_tokens_per_user: Option<u64>,
    timeout_ms: Option<u32>,
    ty_canister: Option<String>,
) -> Result<modules::brain::BrainStatus, String> {
    if !is_admin_caller() {
        return Err("Only an admin can set the model provider.".to_string());
    }
    modules::brain::set_config(modules::brain::ConfigUpdate {
        provider,
        base_url,
        model,
        api_key,
        max_tokens,
        daily_tokens_per_user,
        timeout_ms,
        ty_canister,
    })?;
    Ok(modules::brain::status(&ic_cdk::caller()))
}

/// Consensus transform for the brain's HTTPS outcall: canonicalises the
/// provider's response so every replica compares the same bytes.
#[query]
fn transform_brain(raw: TransformArgs) -> HttpResponse {
    modules::brain::transform(raw)
}

// --- safety ----------------------------------------------------------------

#[query]
fn safety_status() -> modules::safety::AccountState {
    modules::safety::account_state(&ic_cdk::caller())
}

#[query]
fn safety_flags(limit: u32) -> Vec<modules::safety::FlagRecord> {
    modules::safety::flags(limit as usize, is_admin_caller())
}

#[query]
fn safety_rules() -> Vec<modules::safety::Rule> {
    modules::safety::rules()
}

#[update]
fn add_safety_rule(
    id: String,
    kind: String,
    pattern: String,
    note: String,
) -> Result<modules::safety::Rule, String> {
    modules::safety::add_rule(&id, &kind, &pattern, &note, is_admin_caller())
}

#[query]
fn safety_export() -> modules::safety::ExportBatch {
    if !is_admin_caller() {
        return modules::safety::ExportBatch {
            target: modules::safety::ADMIN_DB_SEAM.to_string(),
            records: Vec::new(),
            generated_at: get_current_time(),
        };
    }
    modules::safety::export_pending()
}

/// The KIP's `safety_flush()`: the outbox goes to ADMIN_DB for real. The record
/// is only removed from the outbox once ADMIN_DB has acknowledged it, so a
/// failed export loses nothing.
/// A self-test probe for the ADMIN_DB seam: records one clearly-labelled
/// `selftest` flag for `principal` so the outbox → export path can be proven
/// without waiting for a real violation. Admin only, and the record says what it
/// is, so the audit log never confuses it with a real flag.
#[update]
fn safety_selftest(principal: Principal) -> Result<u64, String> {
    if !is_admin_caller() {
        return Err("Only admin can run the ADMIN_DB self-test".to_string());
    }
    let flag = modules::safety::record_flag(
        &principal,
        "selftest",
        "ADMIN_DB seam check — not a violation",
        "self-test record written by the admin to prove the export path",
        "soft",
    );
    Ok(flag.id)
}

#[update]
async fn safety_flush() -> Result<u64, String> {
    if !is_admin_caller() {
        return Err("Only admin can flush the flag outbox".to_string());
    }
    let batch = modules::safety::export_pending();
    if batch.records.is_empty() {
        return Ok(0);
    }
    let target = match db::admin_db() {
        Some(p) => p,
        None => {
            return modules::safety::flush();
        }
    };
    match db::export_flags(target, batch.clone()).await {
        Ok(n) => {
            modules::safety::clear_sent(&batch);
            Ok(n)
        }
        // Keep every refusal path: the outbox is untouched and the caller is told
        // exactly where the flags are.
        Err(reason) => Err(format!(
            "ADMIN_DB refused the export ({reason}) — {} flag(s) are still held in the outbox at {}.",
            batch.records.len(),
            get_current_time()
        )),
    }
}

// --- memories --------------------------------------------------------------

#[query]
fn memory_summary() -> Vec<String> {
    let caller = ic_cdk::caller();
    let turns = modules::memories::load(&caller);
    let digest = modules::memories::digest(&caller);
    let mut out = vec![format!(
        "{} turns of {} short-term context",
        turns.len(),
        modules::memories::CAP
    )];
    out.extend(digest);
    out
}

/// The Settings → Tia Memory page reads this: real counts, not placeholders.
#[query]
fn memory_stats() -> modules::memories::MemoryStats {
    modules::memories::stats(&ic_cdk::caller())
}

/// "View all memories": the turns Tia is actually carrying, plus the digest that
/// replaced the ones that fell off the end.
#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct MemoryDetail {
    pub turns: Vec<Turn>,
    pub digest: Vec<String>,
    pub proposals: Vec<modules::memories::Proposal>,
}

#[query]
fn memory_detail() -> MemoryDetail {
    let caller = ic_cdk::caller();
    MemoryDetail {
        turns: modules::memories::load(&caller),
        digest: modules::memories::digest(&caller),
        proposals: modules::memories::proposals(&caller),
    }
}

/// "Clear all memories" — forgets this account's short-term context. The USER_DB
/// archive is untouched, so the record survives while Tia stops reading it.
#[update]
fn clear_memories() -> Result<u64, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in first.".to_string());
    }
    Ok(modules::memories::clear(&caller))
}

#[query]
fn promotion_candidates() -> Vec<modules::memories::Proposal> {
    modules::memories::proposals(&ic_cdk::caller())
}

// --- USER_DB: archive, recall, knowledge-graph backup -----------------------

/// Move this caller's turns older than `before` (default: two days) to USER_DB,
/// then drop them from the canister's own store. USER_DB has to acknowledge the
/// batch first — a failed or unreachable USER_DB leaves the history untouched
/// and answers with the seam's own refusal.
#[update]
async fn archive_history(before: Option<u64>) -> Result<String, String> {
    let principal = ic_cdk::caller();
    let cutoff = before
        .unwrap_or_else(|| get_current_time().saturating_sub(modules::memories::ARCHIVE_AFTER_NS));
    let plan = modules::memories::plan(&principal, cutoff)?;
    let target = match db::user_db() {
        Some(p) => p,
        None => return Err(modules::memories::archive_unavailable("no canister id")),
    };
    let batch = db::UserBatch {
        principal: principal.to_text(),
        turns: plan
            .turns
            .iter()
            .map(|t| db::ArchivedTurn {
                role: t.role.clone(),
                text: t.text.clone(),
                at: t.at,
            })
            .collect(),
        digest: plan.digest_lines.clone(),
        generated_at: plan.batch.generated_at,
    };
    let count = batch.turns.len();
    match db::archive(target, batch).await {
        Ok(stored) => {
            let dropped = modules::memories::apply_archive(&principal, plan.newest_at + 1);
            Ok(format!(
                "{stored} turn(s) archived to USER_DB and {dropped} dropped from the canister; the reasoning traces and the digest stayed."
            ))
        }
        Err(reason) => {
            let _ = count;
            Err(modules::memories::archive_unavailable(&reason))
        }
    }
}

/// Read a caller's archived turns back from USER_DB — the "what did we decide
/// last week" path. `needle` searches, otherwise it pages newest-first.
#[update]
async fn recall_history(needle: String, limit: u64) -> Result<Vec<db::ArchivedTurn>, String> {
    let principal = ic_cdk::caller();
    let target = match db::user_db() {
        Some(p) => p,
        None => return Err(modules::memories::archive_unavailable("no canister id")),
    };
    let page = if needle.trim().is_empty() {
        db::turns(target, principal.to_text(), None, limit.clamp(1, 100)).await
    } else {
        db::search(target, principal.to_text(), needle).await
    };
    match page {
        Ok(page) => Ok(page.turns),
        Err(reason) => Err(modules::memories::archive_unavailable(&reason)),
    }
}

/// Push the knowledge-graph backup blob to USER_DB. Admin only: it is the whole
/// graph, not one user's rows.
#[update]
async fn kg_backup_push() -> Result<String, String> {
    if !is_admin_caller() {
        return Err("Only admin can push a knowledge-graph backup".to_string());
    }
    let target = match db::user_db() {
        Some(p) => p,
        None => return Err(modules::memories::archive_unavailable("no canister id")),
    };
    let blob = modules::knowledge_graph::backup_blob();
    let nodes = modules::knowledge_graph::node_count() as u64;
    let edges = modules::knowledge_graph::edge_count() as u64;
    let bytes = blob.len();
    match db::kg_backup(target, blob, nodes, edges).await {
        Ok(stored) => Ok(format!(
            "knowledge-graph backup of {stored} byte(s) ({nodes} nodes, {edges} edges) stored in USER_DB"
        )),
        Err(reason) => {
            let _ = bytes;
            Err(modules::memories::archive_unavailable(&reason))
        }
    }
}

// --- routing / status ------------------------------------------------------

#[query]
fn route_preview(text: String) -> modules::RoutePreview {
    modules::preview(ic_cdk::caller(), &text)
}

#[query]
fn route_stats() -> (u64, u64, u64) {
    let (rule, model, share) = modules::orchestrator::stats();
    (rule, model, share)
}

#[query]
fn module_status() -> Vec<modules::ModuleStatus> {
    modules::module_status()
}

#[query]
fn gospel_rules() -> Vec<String> {
    modules::gospel::FROZEN_RULES
        .iter()
        .map(|(id, text)| format!("{id}: {text}"))
        .collect()
}

// ---------------------------------------------------------------------------
// Chat surface: the types and the short-term turn store the front end reads.
//
// The answering lives in the modules now; what stays here is the plumbing the
// Candid interface needs — the message types and the HISTORY map (`memories.rs`
// owns the policy over it).
// ---------------------------------------------------------------------------

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Empty {}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub enum Modality {
    Text,
    Voice,
    Image,
    File,
    Command,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct ChatMessage {
    pub content: String,
    pub timestamp: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Turn {
    pub role: String,
    pub text: String,
    pub at: u64,
}

fn history_key(principal: &Principal) -> Vec<u8> {
    principal_to_bytes(principal)
}

fn load_history(principal: &Principal) -> Vec<Turn> {
    HISTORY.with(|h| {
        h.borrow()
            .get(&history_key(principal))
            .and_then(|encoded| Decode!(&encoded, Vec<Turn>).ok())
            .unwrap_or_default()
    })
}

fn push_turn(principal: &Principal, role: &str, text: &str) {
    let mut turns = load_history(principal);
    turns.push(Turn {
        role: role.to_string(),
        text: text.to_string(),
        at: get_current_time(),
    });
    if turns.len() > modules::memories::CAP {
        let keep_from = turns.len() - modules::memories::CAP;
        turns = turns.split_off(keep_from);
    }
    if let Ok(encoded) = Encode!(&turns) {
        HISTORY.with(|h| {
            h.borrow_mut().insert(history_key(principal), encoded);
        });
    }
}

/// Replace a principal's short-term turns wholesale. Used by the archive step
/// once USER_DB has acknowledged what left, so the store shrinks with it.
pub(crate) fn write_history(principal: &Principal, turns: &[Turn]) {
    if let Ok(encoded) = Encode!(&turns.to_vec()) {
        HISTORY.with(|h| {
            h.borrow_mut()
                .insert(history_key(principal), encoded);
        });
    }
}

/// The front end reads its own conversation. Public struct stays `Turn`.
#[query]
fn get_history() -> Vec<Turn> {
    load_history(&ic_cdk::caller())
}

#[query]
fn get_stats() -> Result<Empty, String> {
    Ok(Empty {})
}

/// The front end's method. Unchanged in shape; the reply now comes from the ten
/// modules (`process`), so the live app is answering through the real brain.
#[update]
async fn send_message(text: String, _modality: Modality, _meta: Vec<Empty>) -> Result<ChatMessage, String> {
    let caller = ic_cdk::caller();
    let result = modules::process(caller, &text).await;
    // The answer's shape does not change; a UI command the turn produced is
    // parked here for the front end to take once (`take_ui_command`), so the tab
    // strip can show what she did without a second copy of the reply.
    // Written or cleared every turn: a command left over from an earlier message
    // must not fire again when this one produced none.
    let key = format!("ui:{}", caller.to_text());
    match result.ui_command.clone() {
        Some(command) => state_put(&key, &command),
        None => state_put(&key, ""),
    }
    Ok(ChatMessage {
        content: result.reply,
        timestamp: get_current_time(),
    })
}

// ---------------------------------------------------------------------------
// Browser workstation: fetch a page for the front end.
//
// Public CORS readers (allorigins, corsproxy) are unreliable and mostly paid in
// 2026, so the page goes through a canister HTTPS outcall instead: no CORS, no
// third party. The design puts every outbound call on the `chj4z` HTTP gateway
// (ARCHITECTURE_FINAL §12.2); this is the same mechanism in the KIP until the
// gateway's interface is wired, and moves there without the front end changing.
//
// Cost: an outcall is ~400M cycles + ~0.1M per byte of request and response, so
// max_response_bytes is capped at 400 KB (~0.04 TC per page).
// ---------------------------------------------------------------------------

use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpHeader, HttpMethod, HttpResponse, TransformArgs,
    TransformContext,
};

const MAX_PAGE_BYTES: u64 = 400_000;
const PAGE_FETCH_CYCLES: u128 = 60_000_000_000;

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct PageFetch {
    pub url: String,
    pub status: u16,
    pub content_type: String,
    pub body: String,
}

/// Response transform: consensus needs status, body and the two headers that
/// change what we do next. `location` is kept so a redirect can be followed —
/// bare `iana.org` answers a 301 to `www.iana.org`, and without this the canister
/// read an empty body and called a documentation page an app.
#[query]
fn transform_page(raw: TransformArgs) -> HttpResponse {
    let headers = raw
        .response
        .headers
        .into_iter()
        .filter(|h| {
            let n = h.name.to_ascii_lowercase();
            n == "location" || n == "content-type"
        })
        .collect();
    HttpResponse {
        status: raw.response.status,
        headers,
        body: modules::reference::stable_body(raw.response.body),
    }
}

/// Resolve a `Location` header against the URL it came from. Relative targets are
/// the common case (`/help/example-domains`), so this handles the three shapes a
/// site actually sends.
fn resolve_location(base: &str, location: &str) -> Result<String, String> {
    let location = location.trim();
    if location.is_empty() {
        return Err("The site redirected without saying where to.".to_string());
    }
    if location.starts_with("https://") {
        return Ok(location.to_string());
    }
    if location.starts_with("http://") {
        return Err("That address lands on an insecure (http) page, which I will not fetch.".to_string());
    }
    // scheme://host[/path]
    let without_scheme = base.trim_start_matches("https://");
    let (host, path) = match without_scheme.find('/') {
        Some(i) => (&without_scheme[..i], &without_scheme[i..]),
        None => (without_scheme, "/"),
    };
    if let Some(rest) = location.strip_prefix("//") {
        return Ok(format!("https://{rest}"));
    }
    if location.starts_with('/') {
        return Ok(format!("https://{host}{location}"));
    }
    // Relative to the current directory: replace the last path segment.
    let dir = match path.rfind('/') {
        Some(i) => &path[..=i],
        None => "/",
    };
    Ok(format!("https://{host}{dir}{location}"))
}

fn normalise_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Give me an address to open.".to_string());
    }
    let with_scheme = if trimmed.starts_with("https://") {
        trimmed.to_string()
    } else if trimmed.starts_with("http://") {
        return Err("Only https:// pages can be fetched.".to_string());
    } else if trimmed.contains("://") {
        return Err("Only https:// pages can be fetched.".to_string());
    } else {
        format!("https://{trimmed}")
    };
    Ok(with_scheme)
}

/// The raw outcall, shared by `fetch_page` and `read_page`.
async fn fetch_raw(url: &str) -> Result<(u16, String, String), String> {
    let arg = CanisterHttpRequestArgument {
        url: url.to_string(),
        max_response_bytes: Some(MAX_PAGE_BYTES),
        method: HttpMethod::GET,
        headers: vec![
            HttpHeader {
                name: "User-Agent".to_string(),
                value: "Mozilla/5.0 (compatible; TiaBrowser/1.0)".to_string(),
            },
            HttpHeader {
                name: "Accept".to_string(),
                value: "text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.8".to_string(),
            },
        ],
        body: None,
        transform: Some(TransformContext::from_name("transform_page".to_string(), vec![])),
    };
    // Follow up to four redirects. An outcall never follows one itself, and a
    // great many sites (bare domain → www, http → https) answer with nothing but
    // a 301; treating that as the page is how a documentation site ended up
    // classified as an app.
    let mut target = url.to_string();
    let mut response = None;
    for _hop in 0..4 {
        let arg = CanisterHttpRequestArgument {
            url: target.clone(),
            ..arg.clone()
        };
        let got = match http_request(arg, PAGE_FETCH_CYCLES).await {
            Ok((response,)) => response,
            Err((code, message)) => {
                return Err(format!(
                    "That page could not be reached ({code:?}). {message}\n\nSome sites give every reader a different answer, so the canister cannot agree with itself on what it got. Open it in a real tab."
                ))
            }
        };
        let status: u16 = got.status.0.clone().try_into().unwrap_or(0);
        let location = got
            .headers
            .iter()
            .find(|h| h.name.eq_ignore_ascii_case("location"))
            .map(|h| h.value.clone());
        match (status, location) {
            (301 | 302 | 303 | 307 | 308, Some(loc)) => {
                target = resolve_location(&target, &loc)?;
            }
            _ => {
                response = Some(got);
                break;
            }
        }
    }
    let response = match response {
        Some(r) => r,
        None => {
            return Err(format!(
                "That address kept redirecting (ended at {target}). Open it in a real tab."
            ))
        }
    };
    let content_type = response
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("content-type"))
        .map(|h| h.value.clone())
        .unwrap_or_else(|| "text/html".to_string());
    let text = String::from_utf8_lossy(&response.body).to_string();
    let status: u16 = response.status.0.try_into().unwrap_or(0);
    if status < 200 || status >= 400 {
        return Err(format!("The site answered {status}"));
    }
    Ok((status, content_type, text))
}

// --- per-principal integrations (the APP tabs' account side) ----------------

fn browser_integrations(principal: &Principal) -> Vec<(String, u64)> {
    match get_user_opt(principal) {
        Some(user) => user
            .integrations
            .iter()
            .filter(|i| i.enabled && i.oauth_token.is_some())
            .map(|i| (i.service.clone(), i.connected_at))
            .collect(),
        None => Vec::new(),
    }
}

fn save_integration(principal: &Principal, service: &str, token: &str) -> Result<(), String> {
    let bytes = principal_to_bytes(principal);
    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();
        let encoded = users_ref
            .get(&bytes)
            .ok_or_else(|| "No account for this principal yet — send one message first.".to_string())?;
        let mut user = Decode!(&encoded, User).map_err(|e| format!("Decoding error: {e}"))?;
        // Replace an existing row for the same service rather than duplicating.
        user.integrations.retain(|i| i.service != service);
        user.integrations.push(Integration {
            service: service.to_string(),
            enabled: true,
            oauth_token: Some(token.to_string()),
            connected_at: get_current_time(),
        });
        let new_encoded = Encode!(&user).map_err(|e| format!("Encoding error: {e}"))?;
        users_ref.insert(bytes, new_encoded);
        Ok(())
    })
}

fn remove_integration(principal: &Principal, service: &str) -> Result<(), String> {
    let bytes = principal_to_bytes(principal);
    USERS.with(|users| {
        let mut users_ref = users.borrow_mut();
        let encoded = users_ref
            .get(&bytes)
            .ok_or_else(|| "No account for this principal.".to_string())?;
        let mut user = Decode!(&encoded, User).map_err(|e| format!("Decoding error: {e}"))?;
        let before = user.integrations.len();
        user.integrations.retain(|i| i.service != service);
        if user.integrations.len() == before {
            return Err(format!("{service} was not connected."));
        }
        let new_encoded = Encode!(&user).map_err(|e| format!("Encoding error: {e}"))?;
        users_ref.insert(bytes, new_encoded);
        Ok(())
    })
}

fn get_user_opt(principal: &Principal) -> Option<User> {
    USERS.with(|users| {
        users
            .borrow()
            .get(&principal_to_bytes(principal))
            .and_then(|encoded| Decode!(&encoded, User).ok())
    })
}

#[update]
async fn fetch_page(url: String) -> Result<PageFetch, String> {
    if !url.starts_with("https://") {
        return Err("Only https:// pages can be fetched".to_string());
    }

    let arg = CanisterHttpRequestArgument {
        url: url.clone(),
        max_response_bytes: Some(MAX_PAGE_BYTES),
        method: HttpMethod::GET,
        headers: vec![
            HttpHeader {
                name: "User-Agent".to_string(),
                value: "Mozilla/5.0 (compatible; TiaBrowser/1.0)".to_string(),
            },
            HttpHeader {
                name: "Accept".to_string(),
                value: "text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.8".to_string(),
            },
        ],
        body: None,
        transform: Some(TransformContext::from_name("transform_page".to_string(), vec![])),
    };

    match http_request(arg, PAGE_FETCH_CYCLES).await {
        Ok((response,)) => {
            let content_type = response
                .headers
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case("content-type"))
                .map(|h| h.value.clone())
                .unwrap_or_else(|| "text/html".to_string());

            let text = String::from_utf8_lossy(&response.body).to_string();
            let status: u16 = response.status.0.try_into().unwrap_or(0);
            if status < 200 || status >= 400 {
                return Err(format!("The site answered {status}"));
            }
            Ok(PageFetch {
                url,
                status,
                content_type,
                body: text,
            })
        }
        Err((code, message)) => Err(format!("HTTP outcall failed ({code:?}): {message}")),
    }
}

// --- reader pages, app tabs, tab strip -------------------------------------

/// Take (and clear) the UI command this caller's last message produced, if any.
/// One-shot on purpose: the front end must not replay an old command on reload.
#[update]
fn take_ui_command() -> Option<String> {
    let key = format!("ui:{}", ic_cdk::caller().to_text());
    match state_get(&key) {
        Some(command) if !command.trim().is_empty() => {
            state_put(&key, "");
            Some(command)
        }
        _ => None,
    }
}

/// The reader view's fetch: the same outcall as `fetch_page`, then extraction,
/// inventory and the cache. A cached URL costs no cycles and says so.
#[update]
async fn read_page(url: String) -> Result<modules::browser::PageRead, String> {
    let url = normalise_url(&url)?;
    if let Some(page) = modules::browser::cached(&url) {
        modules::browser::note_cache_hit();
        return Ok(page);
    }
    // A host we already know is an app surface: no fetch at all. These services
    // answer an anonymous GET with a redirect or an empty shell, so a fetch only
    // spends cycles to learn what the table already says.
    let host = modules::browser::host_of(&url);
    if let Some((service, label, _needs)) = modules::browser::app_for_host(&host) {
        let page = modules::browser::PageRead {
            url: url.clone(),
            title: label.to_string(),
            mode: "app".to_string(),
            text: String::new(),
            words: 0,
            links: vec![],
            forms: vec![],
            app_service: Some(service.to_string()),
            from_cache: false,
            fetched_at: get_current_time(),
            status: 0,
            note: format!(
                "{label} is an account surface — it cannot be read as a page. Connect your account and Tia works it through its API."
            ),
        };
        modules::browser::remember(&page);
        return Ok(page);
    }
    if let Some(verdict) = modules::browser::host_verdict(&url) {
        if let Some(service) = verdict.strip_prefix("app:") {
            let label = modules::browser::app_for_host(&modules::browser::host_of(&url))
                .map(|(_, l, _)| l.to_string())
                .unwrap_or_else(|| modules::browser::host_of(&url));
            return Ok(modules::browser::PageRead {
                url: url.clone(),
                title: label.clone(),
                mode: "app".to_string(),
                text: String::new(),
                words: 0,
                links: vec![],
                forms: vec![],
                app_service: Some(service.to_string()),
                from_cache: false,
                fetched_at: get_current_time(),
                status: 0,
                note: format!(
                    "{label} was an account surface last time — going straight to the app tab so this costs no fetch. Connect your account to work it."
                ),
            });
        }
    }
    let (status, content_type, body) = fetch_raw(&url).await?;
    if (300..400).contains(&status) {
        // The outcall does not follow redirects and the transform strips the
        // Location header, so the honest answer is "this address moved" plus the
        // real-tab escape, not a page made of the redirect notice.
        let page = modules::browser::PageRead {
            url: url.clone(),
            title: modules::browser::host_of(&url),
            mode: "app".to_string(),
            text: String::new(),
            words: 0,
            links: vec![],
            forms: vec![],
            app_service: None,
            from_cache: false,
            fetched_at: get_current_time(),
            status,
            note: "This address redirects somewhere else, and a canister cannot follow it. Open it in a real tab, or give me the address it lands on.".to_string(),
        };
        return Ok(page);
    }
    let page = modules::browser::build(&url, status, &content_type, &body);
    modules::browser::remember(&page);
    Ok(page)
}

/// The inventory of a page already read, without re-fetching. Answers "what can I
/// click" and "what does this form want".
#[query]
fn page_inventory(url: String) -> Option<modules::browser::PageRead> {
    modules::browser::cached(&url)
}

#[query]
fn browser_cache_stats() -> modules::browser::CacheStats {
    modules::browser::cache_stats()
}

#[update]
fn browser_clear_cache() -> u64 {
    modules::browser::clear_cache()
}

/// The APP catalog merged with this caller's connection state. Tokens never leave
/// the canister: the status says connected and when, never the token itself.
#[query]
fn my_apps() -> Vec<modules::browser::AppStatus> {
    let mut catalog = modules::browser::app_catalog();
    let connected = browser_integrations(&ic_cdk::caller());
    for app in catalog.iter_mut() {
        if let Some(at) = connected
            .iter()
            .find(|(service, _)| service == &app.service)
            .map(|(_, at)| *at)
        {
            app.connected = true;
            app.connected_at = at;
        }
    }
    catalog
}

/// Store a service token for this caller. The token is never returned by any
/// method and never logged; the receipt names the service only.
#[update]
fn connect_app(service: String, token: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    if caller == Principal::anonymous() {
        return Err("Sign in before connecting a service.".to_string());
    }
    if token.trim().len() < 8 {
        return Err("That does not look like a token.".to_string());
    }
    if token.len() > 8_000 {
        return Err("That token is too large to store.".to_string());
    }
    let service = service.trim().to_lowercase();
    if service.is_empty() {
        return Err("Name the service to connect.".to_string());
    }
    save_integration(&caller, &service, &token)?;
    Ok(format!(
        "{service} is connected for this account. Tia works it through its API; the token stays in the canister and is never shown again."
    ))
}

#[update]
fn disconnect_app(service: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    remove_integration(&caller, service.trim())?;
    Ok(format!("{} disconnected and its token dropped.", service.trim()))
}

/// The tab strip this caller had open, restored on reconnect.
#[query]
fn open_tabs() -> String {
    modules::browser::load_tabs(&ic_cdk::caller())
}

#[update]
fn save_open_tabs(tabs: String) -> Result<(), String> {
    modules::browser::save_tabs(&ic_cdk::caller(), tabs)
}

// Upgrade hooks
#[pre_upgrade]
fn pre_upgrade() {
    // Stable memory persists automatically with StableBTreeMap.
}

#[post_upgrade]
fn post_upgrade() {
    // Gospel version check + the one-time move of whatever the scaffold stored in
    // shared STATE into each module's own memory. Both are idempotent.
    modules::migrate();

    // Gospel, anchors and the admin principal live in stable STATE, so nothing
    // has to be passed in and no upgrade loses them. Rehydrate the heap copy.
    if let Some(admin) = state_get("admin").and_then(|t| Principal::from_text(t).ok()) {
        ADMIN_PRINCIPAL.with(|ap| {
            *ap.borrow_mut() = Some(admin);
        });
    }
    // The owner is admin on every version, including this one and any reinstall.
    if let Ok(owner) = Principal::from_text(OWNER_PRINCIPAL) {
        remember_admin(owner);
    }
}

// Export Candid interface
ic_cdk::export_candid!();

#[cfg(test)]
mod admin_tests {
    use super::*;

    #[test]
    fn the_owner_is_admin_and_nobody_else_is_by_default() {
        // Brent's Internet Identity is the admin from the code, not from whoever
        // installed the canister.
        let owner = Principal::from_text(OWNER_PRINCIPAL).unwrap();
        assert!(is_admin_principal(owner));
        assert!(is_admin_principal(Principal::anonymous()) == false);
        assert!(admin_principals().contains(&owner));
    }
}

#[cfg(test)]
mod caller_binding_tests {
    use super::*;

    fn principal(text: &str) -> Principal {
        Principal::from_text(text).unwrap()
    }

    fn seed_user(who: Principal, balance: u64, oauth: Option<&str>) {
        let user = User {
            user_principal: who,
            profile: UserProfile {
                name: "seed".to_string(),
                email: Some("private@example.test".to_string()),
                timezone: "UTC".to_string(),
                use_case: "general".to_string(),
                created_at: 1,
            },
            token_balance: balance,
            skills_enabled: vec!["notes".to_string()],
            capabilities: CapabilitySettings::default(),
            integrations: vec![Integration {
                service: "gmail".to_string(),
                enabled: true,
                oauth_token: oauth.map(|t| t.to_string()),
                connected_at: 1,
            }],
            violation_log: vec![Violation {
                timestamp: 1,
                violation_type: "spam".to_string(),
                description: "private strike".to_string(),
                strike_count: 1,
            }],
            lockout_until: None,
            is_admin: false,
            tia_os_gospel: "gospel-copy".to_string(),
        };
        let encoded = Encode!(&user).unwrap();
        USERS.with(|users| {
            users
                .borrow_mut()
                .insert(principal_to_bytes(&who), encoded);
        });
    }

    fn seed_session(who: Principal, line: &str) {
        let session = SessionData {
            user_principal: who,
            active_conversation: vec![line.to_string()],
            temp_files: vec![],
            session_start: 1,
            last_activity: 1,
        };
        store_session(&session).unwrap();
    }

    fn stored_balance(who: Principal) -> u64 {
        load_user(who).unwrap().token_balance
    }

    fn user_count() -> u64 {
        USERS.with(|users| users.borrow().len())
    }

    #[test]
    fn another_principal_cannot_read_or_mutate_someone_elses_account() {
        let alice = principal("aaaaa-aa");
        let bob = principal("2vxsx-fae");
        seed_user(alice, 40, Some("secret-oauth-token"));
        seed_user(bob, 7, None);
        seed_session(alice, "alice private turn");
        seed_session(bob, "bob private turn");

        set_test_caller(alice);

        let crossed_read = get_user(bob).unwrap_err();
        assert_eq!(crossed_read, CALLER_MISMATCH);
        assert_eq!(get_token_balance(bob).unwrap_err(), CALLER_MISMATCH);
        assert_eq!(get_enabled_skills(bob).unwrap_err(), CALLER_MISMATCH);
        assert_eq!(is_user_locked_out(bob).unwrap_err(), CALLER_MISMATCH);
        assert_eq!(get_session(bob).unwrap_err(), CALLER_MISMATCH);

        assert_eq!(add_tokens(bob, 5).unwrap_err(), CALLER_MISMATCH);
        assert_eq!(deduct_tokens(bob, 1).unwrap_err(), CALLER_MISMATCH);
        assert_eq!(stored_balance(bob), 7);
        assert_eq!(stored_balance(alice), 40);

        let refusal = block_on(process_message(bob, "hello from alice".to_string()));
        assert_eq!(refusal.intent, "refused");
        assert!(refusal.reply.contains("signed-in caller"));
        assert_eq!(load_user(bob).unwrap().token_balance, 7);

        let own = get_user(alice).unwrap();
        assert_eq!(own.user_principal, alice);
        assert_eq!(own.token_balance, 40);
        assert_eq!(own.profile.email.as_deref(), Some("private@example.test"));
        assert_eq!(get_session(alice).unwrap().active_conversation, vec!["alice private turn"]);
        assert_eq!(add_tokens(alice, 2).unwrap(), 42);
        assert_eq!(deduct_tokens(alice, 2).unwrap(), 40);
    }

    #[test]
    fn get_user_query_omits_oauth_tokens_and_violation_log() {
        let alice = principal("aaaaa-aa");
        seed_user(alice, 3, Some("secret-oauth-token"));
        set_test_caller(alice);

        let view = get_user(alice).unwrap();
        assert!(view.integrations.iter().all(|i| i.oauth_token.is_none()));
        assert!(view.violation_log.is_empty());
        // The stored record still holds the secret for the canister's own use.
        let stored = load_user(alice).unwrap();
        assert_eq!(
            stored.integrations[0].oauth_token.as_deref(),
            Some("secret-oauth-token")
        );
        assert_eq!(stored.violation_log.len(), 1);
    }

    #[test]
    fn anonymous_cannot_read_or_write_a_user_record() {
        let before = user_count();
        set_test_caller(Principal::anonymous());
        let anon = Principal::anonymous();

        assert_eq!(get_user(anon).unwrap_err(), SIGN_IN_FIRST);
        assert_eq!(get_session(anon).unwrap_err(), SIGN_IN_FIRST);
        assert_eq!(add_tokens(anon, 1).unwrap_err(), SIGN_IN_FIRST);
        assert_eq!(deduct_tokens(anon, 1).unwrap_err(), SIGN_IN_FIRST);
        assert_eq!(user_count(), before);

        // Demo chat still binds to the anonymous caller; it does not take
        // another principal's identity.
        assert_eq!(require_same_caller(anon).unwrap(), anon);
        let victim = principal("aaaaa-aa");
        assert_eq!(require_same_caller(victim).unwrap_err(), CALLER_MISMATCH);

        let profile = UserProfile {
            name: "Demo".to_string(),
            email: None,
            timezone: "UTC".to_string(),
            use_case: "general".to_string(),
            created_at: 1,
        };
        assert_eq!(create_user(profile).unwrap_err(), SIGN_IN_FIRST);
        assert_eq!(user_count(), before);
        let refusal = block_on(process_message(victim, "impersonate".to_string()));
        assert_eq!(refusal.intent, "refused");
    }

    #[test]
    fn another_principal_cannot_write_someone_elses_violation_log() {
        let alice = principal("aaaaa-aa");
        let bob = principal("2vxsx-fae");
        seed_user(alice, 1, None);
        seed_user(bob, 1, None);
        set_test_caller(alice);

        assert_eq!(
            add_violation(bob, "spam".to_string(), "forged".to_string()).unwrap_err(),
            CALLER_MISMATCH
        );
        let bob_log = load_user(bob).unwrap();
        assert_eq!(bob_log.violation_log.len(), 1);
        assert_eq!(bob_log.violation_log[0].description, "private strike");
        assert!(bob_log.lockout_until.is_none());
        assert_eq!(load_user(alice).unwrap().violation_log.len(), 1);
    }

    #[test]
    fn update_profile_reply_omits_oauth_tokens_and_violation_log() {
        let alice = principal("aaaaa-aa");
        seed_user(alice, 3, Some("secret-oauth-token"));
        set_test_caller(alice);

        let view = update_profile(UserProfile {
            name: "Alice".to_string(),
            email: Some("alice@example.test".to_string()),
            timezone: "UTC".to_string(),
            use_case: "general".to_string(),
            created_at: 1,
        })
        .unwrap();
        assert_eq!(view.profile.name, "Alice");
        assert!(view.integrations.iter().all(|i| i.oauth_token.is_none()));
        assert!(view.violation_log.is_empty());

        let stored = load_user(alice).unwrap();
        assert_eq!(stored.profile.name, "Alice");
        assert_eq!(
            stored.integrations[0].oauth_token.as_deref(),
            Some("secret-oauth-token")
        );
        assert_eq!(stored.violation_log.len(), 1);
    }

    fn block_on<F: std::future::Future>(fut: F) -> F::Output {
        use std::sync::Arc;
        use std::task::{Context, Poll, Wake, Waker};

        struct Noop;
        impl Wake for Noop {
            fn wake(self: Arc<Self>) {}
        }

        let waker = Waker::from(Arc::new(Noop));
        let mut cx = Context::from_waker(&waker);
        let mut fut = std::pin::pin!(fut);
        loop {
            match fut.as_mut().poll(&mut cx) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }
}
