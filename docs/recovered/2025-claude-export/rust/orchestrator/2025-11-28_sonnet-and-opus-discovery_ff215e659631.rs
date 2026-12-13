// BURN_SCHEDULER canister (NEW! - might be missing)
// OR built into Orchestrator?

#[update]
async fn check_and_execute_burns() {
    // Called by ICP heartbeat every hour
    let now = ic_cdk::api::time();
    
    // Get all users with burn_date <= now
    let users_to_burn = get_pending_burns(now).await;
    
    for user in users_to_burn {
        let balance = check_wallet_balance(user.principal).await;
        
        if balance >= user.tier_cost {
            // Execute burn
            burn_tokens(user.principal, user.tier_cost).await;
            
            // Update next burn date (+30 days)
            update_next_burn(user.principal, now + 30_DAYS).await;
            
            // Send email receipt
            send_burn_receipt(user.principal).await;
        } else {
            // INSUFFICIENT BALANCE!
            handle_insufficient_balance(user.principal).await;
        }
    }
}

async fn handle_insufficient_balance(user: Principal) {
    // Suspend access immediately
    suspend_account(user).await;
    
    // Send email: "Your account is suspended. Add tokens to reactivate."
    send_low_balance_email(user).await;
    
    // Log for admin review
    log_suspension(user, "insufficient_balance").await;
}
