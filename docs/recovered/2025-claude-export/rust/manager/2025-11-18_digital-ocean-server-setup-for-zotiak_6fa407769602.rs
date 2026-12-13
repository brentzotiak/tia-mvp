// work_canister.rs

#[update]
async fn process_user_message(user: Principal, message: String) -> Result<String, String> {
    // FIRST: Check if user has access
    let access_check: Result<(), String> = ic_cdk::call(
        MANAGER_CANISTER,
        "check_user_access",
        (user,)
    )
    .await
    .map_err(|e| format!("Access check failed: {:?}", e))?;
    
    if let Err(error_msg) = access_check {
        // Parse error message
        if error_msg.starts_with("LOCKED|") {
            let parts: Vec<&str> = error_msg.split('|').collect();
            let remaining_seconds = parts[1].parse::<u64>().unwrap_or(0);
            let reason = parts[2];
            
            return Err(format!(
                "Your account is temporarily locked. {} seconds remaining. Reason: {}",
                remaining_seconds,
                reason
            ));
        } else if error_msg.starts_with("BANNED|") {
            return Err(error_msg.replace("BANNED|", ""));
        }
    }
    
    // User has access - proceed with processing
    // ... rest of processing logic
}
