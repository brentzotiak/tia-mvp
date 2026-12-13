// kip_canister.rs - CRITICAL SECURITY CODE

#[query]
fn get_user_data(user: Principal) -> Result<UserData, String> {
    let caller = ic_cdk::caller(); // Who's asking?
    
    // 🔒 SECURITY CHECK: Caller must match requested user
    if caller != user {
        // Log this suspicious attempt
        ic_cdk::println!(
            "⚠️ SECURITY ALERT: {} tried to access {}'s data",
            caller.to_text(),
            user.to_text()
        );
        
        // Send to admin dashboard
        flag_suspicious_access(caller, user);
        
        return Err("Unauthorized: You can only access your own data".to_string());
    }
    
    // Caller matches - OK to proceed
    USER_DATA.with(|data| {
        let data = data.borrow();
        
        if let Some(user_data) = data.get(&caller) {
            Ok(user_data.clone())
        } else {
            Ok(UserData::new(caller))
        }
    })
}

#[query]
fn get_todos(user: Principal) -> Result<Vec<TodoItem>, String> {
    let caller = ic_cdk::caller();
    
    // 🔒 SAME SECURITY CHECK
    if caller != user {
        ic_cdk::println!(
            "⚠️ Attempted todo access: {} → {}",
            caller.to_text(),
            user.to_text()
        );
        return Err("Unauthorized".to_string());
    }
    
    // ... rest of function
}

// 🔒 APPLY THIS CHECK TO EVERY FUNCTION THAT READS USER DATA:
// - get_conversations()
// - get_file_metadata()
// - get_contacts()
// - get_token_balance()
// - get_skills()
// - etc.
