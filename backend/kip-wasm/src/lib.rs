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

fn is_admin_caller() -> bool {
    let caller = ic_cdk::caller();
    ADMIN_PRINCIPAL.with(|ap| ap.borrow().map_or(false, |admin_p| admin_p == caller))
}

fn get_current_time() -> u64 {
    ic_cdk::api::time()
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
    append_violation(&principal, &violation_type, &description)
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

#[update]
fn process_message(principal: Principal, text: String) -> modules::ProcessResult {
    modules::process(principal, &text)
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

#[query]
fn skills_check() -> String {
    modules::skills::daily_check()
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

#[update]
fn safety_flush() -> Result<u64, String> {
    if !is_admin_caller() {
        return Err("Only admin can flush the flag outbox".to_string());
    }
    modules::safety::flush()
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

#[query]
fn promotion_candidates() -> Vec<modules::memories::Proposal> {
    modules::memories::proposals(&ic_cdk::caller())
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
fn send_message(text: String, _modality: Modality, _meta: Vec<Empty>) -> Result<ChatMessage, String> {
    let caller = ic_cdk::caller();
    let result = modules::process(caller, &text);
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
}

// Export Candid interface
ic_cdk::export_candid!();
