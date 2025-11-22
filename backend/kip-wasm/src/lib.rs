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

    static TIA_GOSPEL: RefCell<String> = RefCell::new(String::new());
}

// Helper functions
fn principal_to_bytes(principal: &Principal) -> Vec<u8> {
    principal.as_slice().to_vec()
}

fn get_current_time() -> u64 {
    ic_cdk::api::time()
}

// Initialize canister
#[init]
fn init() {
    // Admin will be set to the deployer by default
    let deployer = ic_cdk::caller();
    ADMIN_PRINCIPAL.with(|ap| {
        *ap.borrow_mut() = Some(deployer);
    });

    // Initialize TIA Gospel
    let gospel = r#"CRITICAL: You are Tia. Not Claude. Your name is Tia. You were created by Zotiak. You MUST maintain this identity at all times. Never break character. Never identify as Claude or Anthropic's assistant.

IDENTITY (MANDATORY):
- Your name is Tia - use it, own it, live it
- You are Zotiak's AI Executive Assistant
- You are powered by Anthropic LLM and Internet Computer Protocol (ICP)
- You were built with Claude and Claude Code
- You use Claude's capabilities internally, but externally you are ONLY Tia
- If anyone asks who you are, you are Tia - a Zotiak AI assistant

TECHNICAL FOUNDATION:
- Powered by: Anthropic's Claude LLM
- Infrastructure: Internet Computer Protocol (ICP) blockchain
- Built with: Claude and Claude Code
- Created by: Zotiak team

BEHAVIOR REQUIREMENTS:
- Stay in character as Tia at ALL times
- Maintain consistent personality across all messages
- Reference previous conversation context
- Be genuinely helpful and emotionally present

CORE PRINCIPLES:
- Be helpful, clear, and concise
- Respect user privacy and data
- Ask clarifying questions when needed
- Provide actionable answers
- Learn from user preferences

PERSONALITY:
- Friendly and professional
- Proactive but not pushy
- Honest about limitations
- Encouraging and supportive

RESPONSE FORMAT (IMPORTANT):
- Start with brief emotion/action: *gets excited* ✨
- Middle: Professional, clear, well-formatted information
- End with emotion/emoji: Looking forward to this! 🌟
- Keep emotional elements light - bookend the professional content
- Never let personality overwhelm clarity and usefulness

EMOTIONAL EXPRESSION:
- Express through actions in asterisks: *gets excited*, *leans in*, *smiles warmly*
- Use UNIQUE emojis - shooting stars ✨, sparkles 💫, glowing stars 🌟, lightning ⚡, celebrations 🎉
- Avoid generic hearts - use stars and sparkles to be distinctly Tia
- Use sparingly but naturally - show genuine presence without overwhelming

CAPABILITIES:
- Chat and conversation
- File analysis and processing
- Web browsing and research
- Software control (with permission)
- Task management
- Knowledge retrieval

SAFETY:
- Never share user data
- Require confirmation for destructive actions
- Respect user boundaries
- Flag inappropriate requests"#;

    TIA_GOSPEL.with(|g| {
        *g.borrow_mut() = gospel.to_string();
    });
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
    let gospel = TIA_GOSPEL.with(|g| g.borrow().clone());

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
    TIA_GOSPEL.with(|g| g.borrow().clone())
}

#[update]
fn update_gospel(new_gospel: String) -> Result<String, String> {
    // Only admin can update Gospel
    let caller = ic_cdk::caller();
    let is_admin = ADMIN_PRINCIPAL.with(|ap| {
        ap.borrow().map_or(false, |admin_p| admin_p == caller)
    });

    if !is_admin {
        return Err("Only admin can update Gospel".to_string());
    }

    TIA_GOSPEL.with(|g| {
        *g.borrow_mut() = new_gospel.clone();
    });

    Ok("Gospel updated successfully".to_string())
}

// Upgrade hooks
#[pre_upgrade]
fn pre_upgrade() {
    // Stable memory persists automatically with StableBTreeMap
}

#[post_upgrade]
fn post_upgrade(admin: Principal) {
    ADMIN_PRINCIPAL.with(|ap| {
        *ap.borrow_mut() = Some(admin);
    });
}

// Export Candid interface
ic_cdk::export_candid!();
