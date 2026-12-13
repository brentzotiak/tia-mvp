// Tia's KIP usage - SIMPLE!

use ic_stable_structures::{StableBTreeMap, DefaultMemoryImpl};

// User data structure
#[derive(CandidType, Deserialize, Clone)]
struct UserData {
    todos: Vec<TodoItem>,
    conversations: Vec<Conversation>,
    files: Vec<FileMetadata>,
    contacts: Vec<Contact>,
    preferences: UserPreferences,
    token_balance: u64,
}

// Simple storage
thread_local! {
    static USER_DATA: RefCell<StableBTreeMap<Principal, UserData, Memory>> = 
        RefCell::new(StableBTreeMap::init(memory));
}

// Simple operations
#[query]
fn get_user_data(user: Principal) -> Result<UserData, String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    
    USER_DATA.with(|data| {
        Ok(data.borrow().get(&user).unwrap_or_default())
    })
}

#[update]
fn save_user_data(user: Principal, data: UserData) -> Result<(), String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    
    USER_DATA.with(|store| {
        store.borrow_mut().insert(user, data);
        Ok(())
    });
    
    Ok(())
}

// That's literally all Tia needs! ✓
// No SQL, no indexes, no transactions
// Just simple key-value storage!
