#[update]
async fn process_refund_request(user: Principal) -> Result<String, String> {
    
    // Check eligibility
    let account_age = get_account_age(user).await;
    if account_age < 7_DAYS {
        return Err("Account must be 7+ days old for refunds".to_string());
    }
    
    // Check if previous refund in last 90 days
    if has_recent_refund(user).await {
        return Err("Only one refund per 90 days".to_string());
    }
    
    // Get balance
    let balance = get_token_balance(user).await;
    if balance < 10 {
        return Err("Minimum refund: 10 TIA".to_string());
    }
    
    // Calculate refund amount
    let refund_icp = balance * CURRENT_TIA_PRICE;
    
    // Execute refund
    transfer_icp(user, refund_icp).await?;
    
    // Burn remaining TIA tokens
    burn_all_tokens(user).await?;
    
    // Close account
    close_account(user).await?;
    
    Ok(format!("Refunded {} ICP. Account closed.", refund_icp))
}
