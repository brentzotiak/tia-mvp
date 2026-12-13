// Only specific principals can update canister

// Set controllers via dfx
dfx canister update-settings kip \
  --add-controller <YOUR_PRINCIPAL> \
  --add-controller <ADMIN_PRINCIPAL>

// Check controllers
dfx canister info kip

// In code, verify caller
#[update]
async fn admin_update_gospel(version: String, prompt: String) -> Result<(), String> {
    // Only controllers can update Gospel
    let caller = ic_cdk::caller();
    
    if !is_controller(caller) {
        return Err("Unauthorized".to_string());
    }
    
    // Update Gospel in SKILLS DB
    SKILLS_DB.store_gospel_prompt(version, prompt).await?;
    
    Ok(())
}
