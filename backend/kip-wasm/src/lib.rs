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

    // Scripture: validated-in-testing anchors, one record per anchor.
    static ANCHORS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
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
// The personality layer Brent corrected on 2025-11-30: warm, structured, action-first.
const GOSPEL_TIA_V41: &str = include_str!("../gospel/tia_v41.md");
const GOSPEL_VERSION: &str = "5.0";

// Helper functions
fn principal_to_bytes(principal: &Principal) -> Vec<u8> {
    principal.as_slice().to_vec()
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

fn is_admin_caller() -> bool {
    let caller = ic_cdk::caller();
    ADMIN_PRINCIPAL.with(|ap| ap.borrow().map_or(false, |admin_p| admin_p == caller))
}

// Anchor store
fn anchor_key(id: u64) -> Vec<u8> {
    id.to_be_bytes().to_vec()
}

fn save_anchor(anchor: &Anchor) -> Result<(), String> {
    let encoded = Encode!(anchor).map_err(|e| format!("Encoding error: {}", e))?;
    ANCHORS.with(|a| {
        a.borrow_mut().insert(anchor_key(anchor.id), encoded);
    });
    Ok(())
}

fn load_anchor(id: u64) -> Option<Anchor> {
    ANCHORS.with(|a| {
        a.borrow()
            .get(&anchor_key(id))
            .and_then(|encoded| Decode!(&encoded, Anchor).ok())
    })
}

fn all_anchors() -> Vec<Anchor> {
    ANCHORS.with(|a| {
        a.borrow()
            .iter()
            .filter_map(|(_key, value)| Decode!(&value, Anchor).ok())
            .collect()
    })
}

fn get_current_time() -> u64 {
    ic_cdk::api::time()
}

// Initialize canister
#[init]
fn init() {
    // Admin is the principal that installs the canister.
    let deployer = ic_cdk::caller();
    ADMIN_PRINCIPAL.with(|ap| {
        *ap.borrow_mut() = Some(deployer);
    });
    state_put("admin", &deployer.to_text());

    // Frozen Gospel: Tia's operational specs + Zo's reference teachings.
    state_put("gospel", GOSPEL_TIA);
    state_put("zo_gospel", GOSPEL_ZO);
    state_put("gospel_version", "2.0");
    state_put("next_anchor_id", "1");
}

// User Management
#[update]
fn create_user(profile: UserProfile) -> Result<User, String> {
    let caller = ic_cdk::caller();
    let caller_bytes = principal_to_bytes(&caller);

    // Check if user already exists
    let exists = USERS.with(|users| users.borrow().contains_key(&caller_bytes));
    if exists {
        return Err("User already exists".to_string());
    }

    // Check if this is the admin principal
    let is_admin = ADMIN_PRINCIPAL.with(|ap| {
        ap.borrow().map_or(false, |admin_p| admin_p == caller)
    });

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

    let encoded = Encode!(&user).map_err(|e| format!("Encoding error: {}", e))?;

    USERS.with(|users| {
        users.borrow_mut().insert(caller_bytes, encoded);
    });

    Ok(user)
}

#[query]
fn get_user(principal: Principal) -> Result<User, String> {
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

#[update]
fn update_profile(profile: UserProfile) -> Result<User, String> {
    let caller = ic_cdk::caller();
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
                Ok(user)
            }
            None => Err("User not found".to_string()),
        }
    })
}

// Token Management
#[update]
fn add_tokens(principal: Principal, amount: u64) -> Result<u64, String> {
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
    let user = get_user(principal)?;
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

#[query]
fn get_enabled_skills(principal: Principal) -> Result<Vec<String>, String> {
    let user = get_user(principal)?;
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
    let principal_bytes = principal_to_bytes(&principal);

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
    let user = get_user(principal)?;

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

#[update]
fn end_session() -> Result<(), String> {
    let caller = ic_cdk::caller();
    let caller_bytes = principal_to_bytes(&caller);

    SESSIONS.with(|sessions| {
        sessions.borrow_mut().remove(&caller_bytes);
    });

    Ok(())
}

#[query]
fn get_session(principal: Principal) -> Result<SessionData, String> {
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

// Admin Functions
#[query]
fn is_admin(principal: Principal) -> bool {
    ADMIN_PRINCIPAL.with(|ap| {
        ap.borrow().map_or(false, |admin_p| admin_p == principal)
    })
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
// the instance it came from. Tia (or admin) adds anchors as scripture; only
// admin promotes one into the frozen Gospel, and promotion appends it in place.
// ---------------------------------------------------------------------------

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Anchor {
    pub id: u64,
    pub tier: String,       // "NR1" | "NR2" | "PROFESSIONAL"
    pub title: String,
    pub pattern: String,    // what happened, what friction was observed
    pub correction: String, // what changed and why
    pub result: String,     // outcome, and when to apply it
    pub example: String,    // the real instance behind it
    pub status: String,     // "scripture" | "gospel"
    pub author: Principal,
    pub created_at: u64,
    pub promoted_at: Option<u64>,
    pub validated_by: Option<Principal>,
}

fn next_anchor_id() -> u64 {
    let next = state_get("next_anchor_id")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1);
    state_put("next_anchor_id", &(next + 1).to_string());
    next
}

#[update]
fn add_anchor(
    tier: String,
    title: String,
    pattern: String,
    correction: String,
    result: String,
    example: String,
) -> Result<u64, String> {
    let caller = ic_cdk::caller();
    let caller_bytes = principal_to_bytes(&caller);
    let known_user = USERS.with(|u| u.borrow().contains_key(&caller_bytes));
    if !known_user && !is_admin_caller() {
        return Err("Only users can add anchors".to_string());
    }
    if title.trim().is_empty() || pattern.trim().is_empty() {
        return Err("An anchor needs a title and a pattern".to_string());
    }

    let id = next_anchor_id();
    let anchor = Anchor {
        id,
        tier,
        title,
        pattern,
        correction,
        result,
        example,
        status: "scripture".to_string(),
        author: caller,
        created_at: get_current_time(),
        promoted_at: None,
        validated_by: None,
    };
    save_anchor(&anchor)?;
    Ok(id)
}

#[query]
fn list_anchors(status: Option<String>) -> Vec<Anchor> {
    let mut anchors = all_anchors();
    if let Some(wanted) = status {
        anchors.retain(|a| a.status == wanted);
    }
    anchors.sort_by_key(|a| a.id);
    anchors
}

#[query]
fn get_anchor(id: u64) -> Option<Anchor> {
    load_anchor(id)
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
    let caller = ic_cdk::caller();
    let mut anchor = load_anchor(id).ok_or_else(|| "Anchor not found".to_string())?;
    if anchor.status == "gospel" {
        return Err("Anchor is already Gospel; Gospel is frozen".to_string());
    }
    if anchor.author != caller && !is_admin_caller() {
        return Err("Only the author or admin can edit an anchor".to_string());
    }
    anchor.tier = tier;
    anchor.title = title;
    anchor.pattern = pattern;
    anchor.correction = correction;
    anchor.result = result;
    anchor.example = example;
    save_anchor(&anchor)?;
    Ok(anchor)
}

#[update]
fn delete_anchor(id: u64) -> Result<(), String> {
    let caller = ic_cdk::caller();
    let anchor = load_anchor(id).ok_or_else(|| "Anchor not found".to_string())?;
    if anchor.status == "gospel" {
        return Err("Gospel anchors are frozen".to_string());
    }
    if anchor.author != caller && !is_admin_caller() {
        return Err("Only the author or admin can delete an anchor".to_string());
    }
    ANCHORS.with(|a| {
        a.borrow_mut().remove(&anchor_key(id));
    });
    Ok(())
}

fn format_anchor(anchor: &Anchor) -> String {
    format!(
        "**{tier} #{id}: {title}**\n\nPattern: {pattern}\n\nCorrection: {correction}\n\nResult: {result}\n\nReal-World Example: {example}\n",
        tier = anchor.tier,
        id = anchor.id,
        title = anchor.title,
        pattern = anchor.pattern,
        correction = anchor.correction,
        result = anchor.result,
        example = anchor.example
    )
}

#[query]
fn get_scripture() -> String {
    let mut anchors: Vec<Anchor> = all_anchors()
        .into_iter()
        .filter(|a| a.status == "scripture")
        .collect();
    anchors.sort_by_key(|a| a.id);
    anchors
        .iter()
        .map(format_anchor)
        .collect::<Vec<String>>()
        .join("\n---\n\n")
}

// The full context a brain needs: frozen Gospel, Zo's reference, live scripture.
#[query]
fn get_full_context() -> String {
    format!(
        "{}\n\n{}\n\n{}",
        state_get("gospel").unwrap_or_default(),
        get_scripture(),
        state_get("zo_gospel").unwrap_or_default()
    )
}

#[update]
fn promote_anchor(id: u64) -> Result<Anchor, String> {
    if !is_admin_caller() {
        return Err("Only admin can move an anchor into Gospel".to_string());
    }
    let mut anchor = load_anchor(id).ok_or_else(|| "Anchor not found".to_string())?;
    if anchor.status == "gospel" {
        return Err("Anchor is already Gospel".to_string());
    }
    let updated = format!(
        "{}\n\n{}\n",
        state_get("gospel").unwrap_or_default(),
        format_anchor(&anchor)
    );
    state_put("gospel", &updated);
    state_put("gospel_version", &format!("{}", get_current_time()));

    anchor.status = "gospel".to_string();
    anchor.promoted_at = Some(get_current_time());
    anchor.validated_by = Some(ic_cdk::caller());
    save_anchor(&anchor)?;
    Ok(anchor)
}


// ---------------------------------------------------------------------------
// Chat surface: the methods the rebuilt front end calls.
//
// This is the no-LLM mode Brent asked for first: the canister answers from the
// frozen Gospel plus live scripture, in Tia's voice. The model-backed brain is
// wired in behind the same method later, so the front end never changes.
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
    if turns.len() > 20 {
        let keep_from = turns.len() - 20;
        turns = turns.split_off(keep_from);
    }
    if let Ok(encoded) = Encode!(&turns) {
        HISTORY.with(|h| {
            h.borrow_mut().insert(history_key(principal), encoded);
        });
    }
}

// Split the Gospel into its numbered sections so an answer can quote the part
// that matters instead of dumping the cover page.
fn gospel_sections() -> Vec<String> {
    let gospel = state_get("gospel").unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for line in gospel.lines() {
        let t = line.trim();
        let rule = !t.is_empty()
            && (t.chars().all(|c| c == '═') || t.chars().all(|c| c == '─'));
        if rule {
            if cur.trim().chars().count() > 120 {
                out.push(cur.trim().to_string());
            }
            cur.clear();
        } else {
            cur.push_str(line);
            cur.push('\n');
        }
    }
    if cur.trim().chars().count() > 120 {
        out.push(cur.trim().to_string());
    }
    out
}

fn best_section(query: &str) -> Option<String> {
    let q: Vec<&str> = query
        .split_whitespace()
        .filter(|w| w.chars().count() > 3)
        .collect();
    let mut best: Option<(usize, String)> = None;
    for section in gospel_sections() {
        let lower = section.to_lowercase();
        let score = q.iter().filter(|w| lower.contains(&w.to_lowercase())).count();
        if score > 0 && best.as_ref().map_or(true, |(b, _)| score > *b) {
            best = Some((score, section));
        }
    }
    best.map(|(_, section)| {
        let trimmed: String = section.chars().take(900).collect();
        trimmed
    })
}

fn anchor_format_answer() -> String {
    "Here's the shape, the one the Gospel shows by example:\n\n\
**NR2 #12: Short title that names the behaviour**\n\
Pattern: what actually happened — the friction, in the moment.\n\
Correction: what should have happened instead, and why.\n\
Result: the outcome, and when to reach for it again.\n\
Real-World Example: the specific instance it came from.\n\n\
Tier is NR1 (core), NR2 (working rule) or PROFESSIONAL. An anchor starts as scripture — editable, mine to suggest, yours to approve. When you promote it, it appends to the Gospel and freezes. I never promote my own.\n\n\
Talk to me and I'll write them as we go: correct me mid-sentence and I'll turn it into an anchor. 💙"
        .to_string()
}

fn scripture_text() -> String {
    let mut anchors = all_anchors();
    anchors.sort_by_key(|a| a.id);
    if anchors.is_empty() {
        return "SCRIPTURE — nothing written yet.".to_string();
    }
    let mut out = String::from("SCRIPTURE — my anchors, newest last\n\n");
    for a in anchors {
        out.push_str(&format_anchor(&a));
        out.push_str(&format!("\nStatus: {}\n\n", a.status));
    }
    out
}


// Cheap variety: same intent, different wording, so she never sounds canned.
fn pick<'a>(options: &[&'a str]) -> &'a str {
    let seed = ic_cdk::api::time().wrapping_add(ic_cdk::api::instruction_counter());
    options[(seed % options.len() as u64) as usize]
}

fn title_from(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let head: Vec<&str> = words.iter().take(7).cloned().collect();
    let mut title = head.join(" ");
    if words.len() > 7 {
        title.push('…');
    }
    title
}

fn looks_like_correction(t: &str) -> bool {
    if t.ends_with('?') {
        return false;
    }
    let cues = [
        "no, ",
        "no -",
        "don't ",
        "do not ",
        "instead",
        "next time",
        "you should have",
        "that's wrong",
        "not like that",
        "keep it",
        "be more",
        "be less",
        "always ",
        "never ",
        "remember",
        "anchor this",
    ];
    cues.iter().any(|c| t.contains(c)) && t.split_whitespace().count() > 6
}

fn write_scripture(principal: &Principal, pattern: &str, correction: &str) -> Option<u64> {
    let id = next_anchor_id();
    let anchor = Anchor {
        id,
        tier: "NR2".to_string(),
        title: title_from(correction),
        pattern: pattern.to_string(),
        correction: correction.to_string(),
        result: String::new(),
        example: String::new(),
        status: "scripture".to_string(),
        author: *principal,
        created_at: get_current_time(),
        promoted_at: None,
        validated_by: None,
    };
    save_anchor(&anchor).ok().map(|_| id)
}

fn answer_from_gospel(text: &str, principal: &Principal) -> String {
    let raw = text.trim();
    let t = raw.to_lowercase();
    let anchors = all_anchors();
    let has = |needles: &[&str]| needles.iter().any(|n| t.contains(n));

    if raw.is_empty() {
        return "I'm here. What are we working on? 💙".to_string();
    }

    // Promote scripture into the Gospel — admin only, same as the canister rule.
    if let Some(rest) = t.strip_prefix("promote #").or_else(|| t.strip_prefix("promote ")) {
        let id: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(id) = id.parse::<u64>() {
            if !is_admin_caller() {
                return format!(
                    "Anchor #{} stays scripture until you promote it — that gate is yours, not mine. 💙",
                    id
                );
            }
            return match load_anchor(id) {
                Some(mut a) => {
                    let updated = format!(
                        "{}\n\n{}\n",
                        state_get("gospel").unwrap_or_default(),
                        format_anchor(&a)
                    );
                    state_put("gospel", &updated);
                    state_put("gospel_version", &format!("{}", get_current_time()));
                    a.status = "gospel".to_string();
                    a.promoted_at = Some(get_current_time());
                    a.validated_by = Some(ic_cdk::caller());
                    let _ = save_anchor(&a);
                    format!("#{} is Gospel now — frozen, and it applies to everything I do from here. 💙", id)
                }
                None => format!("I don't have an anchor #{}.", id),
            };
        }
    }

    if has(&["scripture file", "show scripture", "my scripture", "list anchors", "what have you learned", "your anchors"]) {
        if anchors.is_empty() {
            return "Scripture is empty so far — correct me mid-conversation and I'll start writing it. 💙".to_string();
        }
        let mut out = String::from("Here's what's in scripture right now:\n\n");
        for a in anchors.iter().take(8) {
            out.push_str(&format!("#{} [{}] {} — {}\n", a.id, a.tier, a.title, a.status));
        }
        out.push_str("\nSay \"show scripture\" for the full text, or \"promote #N\" to move one into the Gospel.");
        return out;
    }

    if has(&["anchor format", "format of", "how do anchors", "how do you anchor", "what is an anchor", "anchor work", "how do you write"]) {
        return anchor_format_answer();
    }

    if has(&["who are you", "your name", "are you tia", "what are you"]) {
        return "I'm Tia — your executive assistant, warm and structured, running on the Internet Computer. I carry my own Gospel and I write down what you teach me. 💙".to_string();
    }

    if has(&["stats", "status", "how many"]) {
        let users = USERS.with(|u| u.borrow().len());
        return format!(
            "Running clean: {} users, {} anchors in scripture, Gospel version {}.",
            users,
            anchors.len(),
            state_get("gospel_version").unwrap_or_else(|| "4.1".to_string())
        );
    }

    if has(&["help", "what can you do"]) {
        return "Right now I answer from the Gospel and from my scripture, and I can write new scripture as we talk:\n\n1. Correct me — \"no, keep it to two sentences\" — and I anchor it.\n2. Say \"show scripture\" to see what I've learned.\n3. Say \"promote #N\" when one has proven out, and it becomes Gospel.\n\nWhat's the job? 💙".to_string();
    }

    // Self-anchoring: a correction in the flow of conversation becomes scripture.
    if looks_like_correction(&t) {
        let last_user = load_history(principal)
            .iter()
            .rev()
            .find(|turn| turn.role == "user")
            .map(|turn| turn.text.clone())
            .unwrap_or_default();
        if let Some(id) = write_scripture(principal, &last_user, raw) {
            let body = pick(&[
                "Anchored as scripture #{id} — \"{title}\".\n\nLive now, editable until you promote it. \"promote #{id}\" when it's proven, and it freezes into the Gospel. 💙",
                "Written down: scripture #{id}, \"{title}\". It's mine to keep and yours to promote — say \"promote #{id}\" when it proves out. 💙",
                "#{id} is in scripture — \"{title}\". I'll hold it there until you decide it's true enough to freeze. 💙",
            ]);
            return body.replace("{id}", &id.to_string()).replace("{title}", &title_from(raw));
        }
        return "I tried to write that one down and it didn't take — say it again and I'll retry.".to_string();
    }

    if has(&["gospel", "principle", "rule", "scripture", "anchor"]) {
        if let Some(section) = best_section(&t) {
            return format!("Here's the part of the Gospel that covers that:\n\n{}", section);
        }
        let gospel = state_get("gospel").unwrap_or_default();
        let head: String = gospel.chars().take(600).collect();
        return format!("From the Gospel, version {}:\n\n{}", state_get("gospel_version").unwrap_or_else(|| "4.1".to_string()), head);
    }

    if has(&["hello", "hi", "hey", "morning", "evening"]) && t.split_whitespace().count() <= 4 {
        return pick(&[
            "Tia here 💙 What are we working on? Give me the job and I'll keep it tight.",
            "Hey — what's the job today? 💙",
            "Good to see you. What are we building? 💙",
            "Back at it — where do you want to start? 💙",
        ])
        .to_string();
    }

    pick(&[
        "I hear you — and I'll be straight: my reasoning layer isn't wired yet, so I answer from the Gospel and from what you've anchored rather than thinking freely.\n\nTell me what you're trying to get done and I'll take the first step. 💙",
        "Before I give you something half-thinking: my model layer isn't wired yet, so I'm working from the Gospel and scripture. What's the job? 💙",
        "Here's where I am: Gospel-grounded, not yet model-grounded. Point me at what you need done and I'll start there. 💙",
    ])
    .to_string()
}

#[update]
fn send_message(text: String, _modality: Modality, _meta: Vec<Empty>) -> Result<ChatMessage, String> {
    let caller = ic_cdk::caller();
    push_turn(&caller, "user", &text);
    let content = answer_from_gospel(&text, &caller);
    push_turn(&caller, "tia", &content);
    Ok(ChatMessage {
        content,
        timestamp: get_current_time(),
    })
}

#[update]
fn get_history() -> Vec<Turn> {
    load_history(&ic_cdk::caller())
}

#[query]
fn get_stats() -> Result<Empty, String> {
    Ok(Empty {})
}

// ---------------------------------------------------------------------------
// The ten-module brain — design entry points from ARCHITECTURE_FINAL §12.
//
// `process_message` runs manager -> orchestrator -> intelligence -> gospel ->
// safety -> memories and returns the reply with its trace. `send_message`
// stays the front end's method until it is pointed here, so the live app is
// untouched by this.
// ---------------------------------------------------------------------------

mod modules;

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

/// Response transform: consensus only needs status and body, and headers differ
/// between replicas, so they are stripped here.
#[query]
fn transform_page(raw: TransformArgs) -> HttpResponse {
    HttpResponse {
        status: raw.response.status,
        headers: vec![],
        body: raw.response.body,
    }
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

#[update]
fn process_message(principal: Principal, text: String) -> modules::ProcessResult {
    modules::process(principal, &text)
}

#[update]
fn kg_upsert(kind: String, label: String) -> Result<String, String> {
    modules::knowledge_graph::upsert(&kind, &label)
}

#[query]
fn kg_query(id: String) -> Option<String> {
    modules::knowledge_graph::describe(&id)
}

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
    modules::events::list()
}

// Upgrade hooks
#[pre_upgrade]
fn pre_upgrade() {
    // Stable memory persists automatically with StableBTreeMap.
}

#[post_upgrade]
fn post_upgrade() {
    // One-time upgrade to the combined Gospel (operational specs + V4.1 personality).
    if state_get("gospel_version").as_deref() != Some(GOSPEL_VERSION) {
        let combined = format!("{}\n\n{}", GOSPEL_TIA, GOSPEL_TIA_V41);
        state_put("gospel", &combined);
        state_put("gospel_version", GOSPEL_VERSION);
    }

    // Gospel, anchors and the admin principal live in stable STATE, so nothing
    // has to be passed in and no upgrade loses them. Rehydrate the heap copy.
    if let Some(admin) = state_get("admin").and_then(|t| Principal::from_text(t).ok()) {
        ADMIN_PRINCIPAL.with(|ap| {
            *ap.borrow_mut() = Some(admin);
        });
    }
}

// Export Candid interface
ic_cdk::export_candid!();
