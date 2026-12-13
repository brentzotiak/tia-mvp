// kip/src/lib.rs

#[update]
async fn process_message(
    message: String,
    image_data: Option<Vec<u8>>,
) -> Result<TIAResponse, String> {
    let principal = ic_cdk::caller();
    
    // ===== FIRST CHECK: IS USER LOCKED OUT? =====
    match check_if_flagged(principal) {
        Err(FlagError::ManuallyBanned { reason }) => {
            // NEVER let them through
            return Err(format!("Account banned: {:?}", reason));
        }
        Err(FlagError::TemporaryLockout { level, time_remaining }) => {
            // BLOCKED!
            return Err(format!(
                "Account temporarily restricted (Level {}). Time remaining: {}",
                level, time_remaining
            ));
        }
        Ok(()) => {
            // Continue with processing
        }
    }
    
    // ===== REST OF MESSAGE PROCESSING =====
    // (Safety check, routing, etc.)
    
    Ok(response)
}

// ===== SETTINGS PAGE (NO lockout check needed!) =====

#[query]
fn get_user_settings() -> Result<UserSettings, String> {
    let principal = ic_cdk::caller();
    
    // NO check_if_flagged() here!
    // Settings are always readable
    
    KIP_STORAGE.with(|storage| {
        storage.borrow()
            .get(&principal)
            .map(|data| data.settings)
            .ok_or("No settings found".to_string())
    })
}

#[query]
fn get_flag_status() -> Result<FlagStatus, String> {
    let principal = ic_cdk::caller();
    
    // NO check_if_flagged() here!
    // Users can always see their flag status
    
    flagging::get_my_flag_status()
        .ok_or("No flags recorded".to_string())
}

// ===== ADMIN DASHBOARD (Always accessible!) =====

#[query]
fn admin_view_all_flags() -> Vec<UserFlagData> {
    // Only admins can call this
    verify_admin()?;
    
    // NO check_if_flagged()!
    // Admins are never blocked
    
    flagging::get_all_flags()
}

#[update]
fn admin_ban_user(principal: Principal, reason: String) {
    // Only admins can call this
    verify_admin()?;
    
    // NO check_if_flagged()!
    // Admins can always act
    
    flagging::manual_ban(principal, reason);
}
