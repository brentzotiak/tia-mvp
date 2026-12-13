// manager_canister.rs

#[update]
async fn get_user_context(user: Principal) -> Result<UserContext, String> {
    let caller = ic_cdk::caller();
    
    // 🔒 DOUBLE-CHECK: Only WORK canisters can call this
    if !is_work_canister(caller) {
        return Err("Only WORK canisters can request context".to_string());
    }
    
    // Get the user's KIP canister
    let kip_canister = route_to_kip_canister(user);
    
    // Call KIP with user's Principal
    // KIP will enforce that this is legitimate
    let user_data: UserData = ic_cdk::call(
        kip_canister,
        "get_user_data",
        (user,) // ← This Principal must match the actual user
    )
    .await?;
    
    Ok(UserContext::from(user_data))
}

// 🔒 WORK canisters are pre-authorized (whitelist)
fn is_work_canister(principal: Principal) -> bool {
    WORK_CANISTERS.with(|canisters| {
        canisters.borrow().iter().any(|w| w.canister_id == principal)
    })
}
