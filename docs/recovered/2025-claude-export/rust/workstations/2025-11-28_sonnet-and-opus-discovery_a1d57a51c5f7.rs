use candid::{CandidType, Deserialize, Principal};
use ic_cdk_macros::{query, update};

#[derive(CandidType, Deserialize, Clone)]
pub struct Response {
    text: String,
    ui_commands: Vec<UICommand>,
    workstation_context: Option<String>,
}

#[derive(CandidType, Deserialize, Clone)]
pub enum UICommand {
    OpenWorkstation(String),
    CreateFile { name: String, file_type: String },
    Navigate(String),
    UpdateSettings(UserSettings),
    ShowNotification(String),
}

// ========================================
// UPDATE CALL (2-4 seconds, requires consensus)
// ========================================
#[update]
async fn process_message(user: Principal, message: String) -> Response {
    // 1. Load Gospel prompt from SKILLS DB
    let gospel_prompt = load_gospel_prompt("v5.0");
    
    // 2. Build full prompt (Gospel + user context)
    let user_context = get_user_context(user);
    let full_prompt = format!(
        "{}\n\nUser: {}\nMessage: {}",
        gospel_prompt,
        user_context,
        message
    );
    
    // 3. Call LLM (Anthropic)
    let llm_response = call_anthropic(full_prompt).await;
    
    // 4. Parse JSON response from LLM
    let parsed: serde_json::Value = serde_json::from_str(&llm_response).unwrap();
    
    // 5. Extract UI commands
    let ui_commands = parse_ui_commands(&parsed["ui_commands"]);
    
    // 6. Return response
    Response {
        text: parsed["text"].as_str().unwrap().to_string(),
        ui_commands,
        workstation_context: None,
    }
}

// ========================================
// DEDICATED UI UPDATE CALLS (for direct control)
// ========================================

#[update]
async fn open_workstation(user: Principal, workstation: String) -> Result<(), String> {
    // Validate workstation exists
    let valid_workstations = vec![
        "music_studio", "chess", "code", "browser", 
        "math", "writing", "research", "design", "video", "3d"
    ];
    
    if !valid_workstations.contains(&workstation.as_str()) {
        return Err("Invalid workstation".to_string());
    }
    
    // Update user's current workstation
    update_user_workstation(user, workstation);
    
    Ok(())
}

#[update]
async fn create_file(
    user: Principal,
    name: String,
    file_type: String,
    content: Vec<u8>,
) -> Result<String, String> {
    // Use file_handler
    let file_id = file_handler::create_file(user, name, file_type, content).await?;
    
    Ok(file_id)
}

// ========================================
// QUERIES (Fast, read-only)
// ========================================

#[query]
fn get_user_settings(user: Principal) -> UserSettings {
    // Read from heap (fast!)
    get_settings_from_heap(user)
}

#[query]
fn get_conversations(
    user: Principal,
    start: u64,
    end: u64,
) -> Vec<Message> {
    // Read from heap (2-day hot data)
    get_convos_from_heap(user, start, end)
}
