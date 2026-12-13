// When user action happens, update aggregates

#[update]
fn burn_tokens(user: Principal, amount: u64) -> Result<(), String> {
    // 1. Burn user's tokens (in KIP)
    burn_user_tokens(user, amount)?;
    
    // 2. Update admin aggregates (in Admin canister)
    update_admin_stats(|stats| {
        stats.total_tokens_burned_today += amount;
        stats.update_avg_tokens_per_user();
    });
    
    Ok(())
}

#[update]
fn create_user(principal: Principal) -> Result<(), String> {
    // 1. Create user data (in KIP)
    create_user_in_kip(principal)?;
    
    // 2. Update admin aggregates
    update_admin_stats(|stats| {
        stats.total_users += 1;
        stats.new_this_week += 1;
    });
    
    Ok(())
}

// Admin dashboard just reads these aggregates!
// No expensive queries needed! ✓
