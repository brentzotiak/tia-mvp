// If user tries multiple unauthorized access attempts, auto-ban

#[update]
fn check_user_access(user: Principal) -> Result<(), String> {
    // ... existing lockout checks ...
    
    // Check for cross-user access attempts
    let recent_violations = count_cross_user_attempts(user, 3600); // Last hour
    
    if recent_violations >= 5 {
        // Trying to probe other users' data
        ban_user(user, "Multiple unauthorized data access attempts");
        return Err("Account banned for security violation".to_string());
    }
    
    Ok(())
}
