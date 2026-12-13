// kip_memory.rs - Stable Storage Implementation

use ic_stable_structures::{
    StableBTreeMap, StableVec, DefaultMemoryImpl, Memory
};

// Stable Memory Types
type StableMemory = DefaultMemoryImpl;

// User data stored in stable memory
#[derive(CandidType, Deserialize)]
struct UserData {
    user_id: Principal,
    
    // To-dos (always stable)
    todos: Vec<TodoItem>,
    
    // Files (metadata only, actual files local)
    file_index: Vec<FileMetadata>,
    
    // Conversations (compressed)
    conversations: ConversationHistory,
    
    // Contacts
    contacts: Vec<Contact>,
    
    // Preferences
    preferences: UserPreferences,
    
    // Skills
    active_skills: Vec<Skill>,
    
    // Token balance
    token_balance: u64,
    
    // Work routing
    workflows: Vec<Workflow>,
    
    // Learned patterns
    patterns: DailyPatterns,
}

// Initialize stable storage
thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<StableMemory>> = 
        RefCell::new(MemoryManager::init(StableMemory::default()));
    
    // User data map (Principal -> UserData)
    static USER_DATA: RefCell<StableBTreeMap<Principal, UserData, StableMemory>> = 
        RefCell::new(StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0)))
        ));
}

// Save to-do to stable memory
#[update]
fn add_todo(todo: TodoItem) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    USER_DATA.with(|data| {
        let mut data = data.borrow_mut();
        
        // Get or create user data
        let mut user_data = data.get(&caller)
            .unwrap_or_else(|| UserData::new(caller));
        
        // Add todo
        user_data.todos.push(todo.clone());
        
        // Save back to stable memory
        data.insert(caller, user_data);
    });
    
    Ok("Todo saved to stable memory".to_string())
}

// Get user's to-do list (from stable memory)
#[query]
fn get_todos(status: Option<TodoStatus>) -> Vec<TodoItem> {
    let caller = ic_cdk::caller();
    
    USER_DATA.with(|data| {
        let data = data.borrow();
        
        if let Some(user_data) = data.get(&caller) {
            // Filter by status if provided
            match status {
                Some(s) => user_data.todos.iter()
                    .filter(|t| t.status == s)
                    .cloned()
                    .collect(),
                None => user_data.todos.clone()
            }
        } else {
            vec![]
        }
    })
}

// Save file metadata
#[update]
fn remember_file(file_meta: FileMetadata) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    USER_DATA.with(|data| {
        let mut data = data.borrow_mut();
        let mut user_data = data.get(&caller)
            .unwrap_or_else(|| UserData::new(caller));
        
        // Add to file index
        user_data.file_index.push(file_meta);
        
        // Save to stable
        data.insert(caller, user_data);
    });
    
    Ok("File metadata saved".to_string())
}

// Daily summary generation (from stable patterns)
#[query]
fn generate_daily_summary() -> DailySummary {
    let caller = ic_cdk::caller();
    
    USER_DATA.with(|data| {
        let data = data.borrow();
        
        if let Some(user_data) = data.get(&caller) {
            DailySummary {
                todos_today: user_data.todos.iter()
                    .filter(|t| t.due_today())
                    .cloned()
                    .collect(),
                
                files_yesterday: user_data.file_index.iter()
                    .filter(|f| f.created_yesterday())
                    .count(),
                
                pending_followups: user_data.contacts.iter()
                    .filter(|c| c.needs_followup())
                    .cloned()
                    .collect(),
                
                routine_suggestions: user_data.patterns
                    .suggest_routines(),
            }
        } else {
            DailySummary::default()
        }
    })
}
