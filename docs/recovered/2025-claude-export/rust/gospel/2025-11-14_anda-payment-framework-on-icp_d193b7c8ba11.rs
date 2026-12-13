use candid::{CandidType, Deserialize, Principal};
use ic_cdk::{query, update};
use ic_cdk_macros::*;
use std::cell::RefCell;
use std::collections::HashMap;

// ============================================================================
// DATA STRUCTURES
// ============================================================================

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Gospel {
    pub core_prompt: String,
    pub skills_library: Vec<Skill>,
    pub corrections: Vec<Correction>,
    pub version: u64,
    pub cache_version: u64,
    pub last_updated: u64,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub implementation: String,
    pub created_at: u64,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Correction {
    pub id: String,
    pub correction_type: String,
    pub description: String,
    pub gospel_version: u64,
    pub created_at: u64,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct TestResult {
    pub success: bool,
    pub message: String,
}

// ============================================================================
// STATE MANAGEMENT
// ============================================================================

thread_local! {
    static GOSPEL: RefCell<Gospel> = RefCell::new(Gospel {
        core_prompt: String::new(),
        skills_library: Vec::new(),
        corrections: Vec::new(),
        version: 0,
        cache_version: 0,
        last_updated: 0,
    });
    
    static ADMIN_PRINCIPALS: RefCell<Vec<Principal>> = RefCell::new(Vec::new());
    
    static SCRIPTURE_TESTING: RefCell<String> = RefCell::new(String::new());
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

fn is_admin(caller: Principal) -> bool {
    ADMIN_PRINCIPALS.with(|admins| {
        admins.borrow().contains(&caller)
    })
}

fn get_timestamp() -> u64 {
    ic_cdk::api::time()
}

// ============================================================================
// INITIALIZATION
// ============================================================================

#[init]
fn init() {
    let caller = ic_cdk::caller();
    
    // Set deployer as first admin
    ADMIN_PRINCIPALS.with(|admins| {
        admins.borrow_mut().push(caller);
    });
    
    // Initialize with basic gospel
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        g.core_prompt = "You are Tia, an AI assistant created by Brent to help users with their tasks.".to_string();
        g.version = 1;
        g.cache_version = 1;
        g.last_updated = get_timestamp();
    });
}

// ============================================================================
// PUBLIC READ FUNCTIONS (Anyone can call)
// ============================================================================

#[query]
fn get_gospel() -> Gospel {
    GOSPEL.with(|gospel| gospel.borrow().clone())
}

#[query]
fn get_gospel_version() -> u64 {
    GOSPEL.with(|gospel| gospel.borrow().version)
}

#[query]
fn get_cache_version() -> u64 {
    GOSPEL.with(|gospel| gospel.borrow().cache_version)
}

#[query]
fn get_skill(skill_id: String) -> Option<Skill> {
    GOSPEL.with(|gospel| {
        gospel.borrow()
            .skills_library
            .iter()
            .find(|s| s.id == skill_id)
            .cloned()
    })
}

#[query]
fn list_skills() -> Vec<Skill> {
    GOSPEL.with(|gospel| gospel.borrow().skills_library.clone())
}

#[query]
fn get_correction_history() -> Vec<Correction> {
    GOSPEL.with(|gospel| gospel.borrow().corrections.clone())
}

// ============================================================================
// ADMIN FUNCTIONS (Require admin Principal)
// ============================================================================

#[update]
fn add_admin(new_admin: Principal) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return Err("Only admins can add new admins".to_string());
    }
    
    ADMIN_PRINCIPALS.with(|admins| {
        let mut admins = admins.borrow_mut();
        if admins.contains(&new_admin) {
            return Err("Principal is already an admin".to_string());
        }
        admins.push(new_admin);
        Ok(format!("Added {} as admin", new_admin))
    })
}

#[query]
fn is_admin_check(principal: Principal) -> bool {
    is_admin(principal)
}

#[update]
fn update_core_prompt(new_prompt: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return Err("Only admins can update gospel".to_string());
    }
    
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        g.core_prompt = new_prompt;
        g.version += 1;
        g.cache_version += 1;
        g.last_updated = get_timestamp();
    });
    
    Ok("Gospel updated successfully".to_string())
}

#[update]
fn test_scripture(test_prompt: String) -> TestResult {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return TestResult {
            success: false,
            message: "Only admins can test scripture".to_string(),
        };
    }
    
    // Store in testing area (doesn't affect production)
    SCRIPTURE_TESTING.with(|testing| {
        *testing.borrow_mut() = test_prompt.clone();
    });
    
    TestResult {
        success: true,
        message: format!("Test scripture saved. Length: {} chars", test_prompt.len()),
    }
}

#[query]
fn get_test_scripture() -> String {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return "Access denied".to_string();
    }
    
    SCRIPTURE_TESTING.with(|testing| testing.borrow().clone())
}

#[update]
fn publish_gospel() -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return Err("Only admins can publish gospel".to_string());
    }
    
    // Move test scripture to production
    let test_scripture = SCRIPTURE_TESTING.with(|testing| testing.borrow().clone());
    
    if test_scripture.is_empty() {
        return Err("No test scripture to publish".to_string());
    }
    
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        g.core_prompt = test_scripture;
        g.version += 1;
        g.cache_version += 1;
        g.last_updated = get_timestamp();
    });
    
    // Clear test area
    SCRIPTURE_TESTING.with(|testing| {
        *testing.borrow_mut() = String::new();
    });
    
    Ok(format!("Gospel published! New version: {}", 
        GOSPEL.with(|g| g.borrow().version)))
}

#[update]
fn add_skill(skill: Skill) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return Err("Only admins can add skills".to_string());
    }
    
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        
        // Check if skill ID already exists
        if g.skills_library.iter().any(|s| s.id == skill.id) {
            return Err(format!("Skill with ID '{}' already exists", skill.id));
        }
        
        g.skills_library.push(skill.clone());
        g.version += 1;
        g.last_updated = get_timestamp();
    });
    
    Ok(format!("Skill '{}' added successfully", skill.name))
}

#[update]
fn remove_skill(skill_id: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return Err("Only admins can remove skills".to_string());
    }
    
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        
        let initial_len = g.skills_library.len();
        g.skills_library.retain(|s| s.id != skill_id);
        
        if g.skills_library.len() == initial_len {
            return Err(format!("Skill '{}' not found", skill_id));
        }
        
        g.version += 1;
        g.last_updated = get_timestamp();
    });
    
    Ok(format!("Skill '{}' removed successfully", skill_id))
}

#[update]
fn add_correction(correction: Correction) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return Err("Only admins can add corrections".to_string());
    }
    
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        g.corrections.push(correction.clone());
        g.last_updated = get_timestamp();
    });
    
    Ok(format!("Correction '{}' added", correction.id))
}

#[update]
fn rollback_gospel(target_version: u64) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    if !is_admin(caller) {
        return Err("Only admins can rollback gospel".to_string());
    }
    
    // NOTE: In production, you'd store version history
    // For now, just decrement version
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        g.version = target_version;
        g.cache_version += 1;
        g.last_updated = get_timestamp();
    });
    
    Ok(format!("Rolled back to version {}", target_version))
}

// ============================================================================
// CANDID EXPORT
// ============================================================================

ic_cdk::export_candid!();
