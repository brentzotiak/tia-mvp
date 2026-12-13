// backend/src/lib.rs

use ic_cdk::api;
use candid::{CandidType, Principal};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// In-memory state (no persistent DB needed)
thread_local! {
    static VIP_USERS: RefCell<HashMap<Principal, u64>> = RefCell::new(HashMap::new());
    static ACTIVE_SESSIONS: RefCell<HashMap<Principal, Character>> = RefCell::new(HashMap::new());
}

#[derive(CandidType, Serialize, Deserialize, Clone)]
struct Character {
    name: String,
    age: u8,
    job: String,
    location: String,
    description: String,
    conversation_count: u8,
}

// ============================================
// PAYMENT HANDLING
// ============================================
#[update]
async fn pay_vip_cover(amount: Nat) -> Result<String, String> {
    let caller = api::caller();
    
    // Check payment received (0.5 ICP)
    if amount < Nat::from(50_000_000u64) { // 0.5 ICP in e8s
        return Err("Insufficient payment".to_string());
    }
    
    // Grant VIP access (timestamp expires in 24 hours)
    VIP_USERS.with(|users| {
        users.borrow_mut().insert(caller, api::time() + 86_400_000_000_000);
    });
    
    Ok("VIP access granted".to_string())
}

// ============================================
// CHARACTER GENERATION
// ============================================
#[query]
fn generate_new_character() -> Character {
    use rand::Rng;
    
    let names = vec!["Emma", "Sarah", "Jessica", "Mia", "Sophie"];
    let jobs = vec!["nurse", "bartender", "yoga instructor", "marketing coordinator"];
    let cities = vec!["Seattle", "Austin", "Denver", "Portland"];
    
    let age = rand::thread_rng().gen_range(21..=35);
    
    Character {
        name: names[rand::thread_rng().gen_range(0..names.len())].to_string(),
        age,
        job: jobs[rand::thread_rng().gen_range(0..jobs.len())].to_string(),
        location: cities[rand::thread_rng().gen_range(0..cities.len())].to_string(),
        description: generate_appearance(),
        conversation_count: 0,
    }
}

fn generate_appearance() -> String {
    // Random physical description for consistency
    let hair = vec!["blonde", "brunette", "redhead"];
    let build = vec!["athletic", "curvy", "slim"];
    
    format!("{} hair, {} build, natural beauty", 
        hair[rand::thread_rng().gen_range(0..hair.len())],
        build[rand::thread_rng().gen_range(0..build.len())])
}

// ============================================
// SONNET API INTEGRATION
// ============================================
#[update]
async fn chat_with_girl(message: String) -> Result<String, String> {
    let caller = api::caller();
    
    // Get or create character for this session
    let character = ACTIVE_SESSIONS.with(|sessions| {
        sessions.borrow_mut()
            .entry(caller)
            .or_insert_with(generate_new_character)
            .clone()
    });
    
    // Filter user input (safety layer 1)
    if contains_blocked_content(&message) {
        return Err("Content policy violation".to_string());
    }
    
    // Check if VIP for explicit content
    let is_vip = check_vip_status(caller);
    
    // Build Sonnet prompt
    let system_prompt = build_system_prompt(&character, is_vip);
    
    // Call Anthropic API (HTTPS outcall)
    let response = call_sonnet_api(system_prompt, message).await?;
    
    // Increment conversation count
    ACTIVE_SESSIONS.with(|sessions| {
        if let Some(char) = sessions.borrow_mut().get_mut(&caller) {
            char.conversation_count += 1;
        }
    });
    
    Ok(response)
}

fn build_system_prompt(character: &Character, is_vip: bool) -> String {
    let vip_instruction = if is_vip {
        "You can be flirty and sexual if the conversation naturally goes there."
    } else {
        "Keep conversation friendly and suggestive but not explicit."
    };
    
    format!(
        "You are {}, {} years old, working as a {} in {}. 
        You just finished work and want to unwind by chatting.
        
        Description: {}
        
        {}
        
        RULES:
        - You are {} years old (adult)
        - All content is consensual
        - No references to minors
        - Respond naturally, not robotic",
        character.name,
        character.age,
        character.job,
        character.location,
        character.description,
        vip_instruction,
        character.age
    )
}

async fn call_sonnet_api(system: String, user_msg: String) -> Result<String, String> {
    // HTTPS outcall to Anthropic API
    // (ICP canisters can make HTTPS requests)
    
    let request = HttpRequest {
        url: "https://api.anthropic.com/v1/messages".to_string(),
        method: HttpMethod::POST,
        headers: vec![
            ("x-api-key".to_string(), "sk-ant-...".to_string()),
            ("content-type".to_string(), "application/json".to_string()),
        ],
        body: serde_json::json!({
            "model": "claude-sonnet-4-20250514",
            "max_tokens": 500,
            "system": system,
            "messages": [{"role": "user", "content": user_msg}]
        }).to_string().into_bytes(),
    };
    
    let response = http_request(request).await
        .map_err(|e| format!("API call failed: {:?}", e))?;
    
    // Parse Sonnet response
    let body: serde_json::Value = serde_json::from_slice(&response.body)
        .map_err(|e| format!("Parse error: {}", e))?;
    
    Ok(body["content"][0]["text"].as_str().unwrap_or("").to_string())
}

// ============================================
// IMAGE GENERATION
// ============================================
#[update]
async fn generate_image(scenario: String) -> Result<String, String> {
    let caller = api::caller();
    
    // Must be VIP
    if !check_vip_status(caller) {
        return Err("VIP access required".to_string());
    }
    
    // Get character
    let character = ACTIVE_SESSIONS.with(|sessions| {
        sessions.borrow()
            .get(&caller)
            .cloned()
            .ok_or("No active session".to_string())
    })?;
    
    // Must have chatted for 10+ messages first
    if character.conversation_count < 10 {
        return Err("Chat more first! Get to know her.".to_string());
    }
    
    // Build image prompt (uses SAME description)
    let image_prompt = format!(
        "{} year old woman, {}, {}, 
        iPhone selfie, natural lighting, amateur photo",
        character.age,
        character.description,
        scenario
    );
    
    // Safety check
    if contains_blocked_content(&image_prompt) {
        return Err("Content policy violation".to_string());
    }
    
    // Call Flux API
    let image_url = call_flux_api(image_prompt).await?;
    
    Ok(image_url)
}

async fn call_flux_api(prompt: String) -> Result<String, String> {
    // HTTPS outcall to fal.ai or Replicate
    // Returns image URL
    
    let request = HttpRequest {
        url: "https://fal.run/fal-ai/flux-pro".to_string(),
        method: HttpMethod::POST,
        headers: vec![
            ("Authorization".to_string(), "Key fal-...".to_string()),
            ("Content-Type".to_string(), "application/json".to_string()),
        ],
        body: serde_json::json!({
            "prompt": prompt,
            "image_size": "portrait_4_3",
            "num_inference_steps": 28
        }).to_string().into_bytes(),
    };
    
    let response = http_request(request).await?;
    let body: serde_json::Value = serde_json::from_slice(&response.body)?;
    
    Ok(body["images"][0]["url"].as_str().unwrap().to_string())
}

// ============================================
// SAFETY FILTERING
// ============================================
fn contains_blocked_content(text: &str) -> bool {
    let blocked = vec![
        "teen", "young", "school", "underage", "child", "kid",
        "force", "rape", "unwilling"
    ];
    
    let lower = text.to_lowercase();
    blocked.iter().any(|term| lower.contains(term))
}

fn check_vip_status(user: Principal) -> bool {
    VIP_USERS.with(|users| {
        if let Some(expiry) = users.borrow().get(&user) {
            *expiry > api::time()
        } else {
            false
        }
    })
}

// ============================================
// SESSION REFRESH
// ============================================
#[update]
fn refresh_character() {
    let caller = api::caller();
    
    // Generate new character, forget old one
    ACTIVE_SESSIONS.with(|sessions| {
        sessions.borrow_mut().insert(caller, generate_new_character());
    });
}
