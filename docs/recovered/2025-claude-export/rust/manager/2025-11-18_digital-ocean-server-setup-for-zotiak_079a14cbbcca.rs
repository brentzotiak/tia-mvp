// manager_canister.rs

#[update]
async fn flag_user(
    user: Principal, 
    abuse_type: AbuseType,
    description: String
) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    // Only WORK canisters or Admin can flag users
    if !is_authorized_flagger(caller) {
        return Err("Unauthorized".to_string());
    }
    
    // Get user's KIP canister
    let kip_canister = route_to_kip_canister(user);
    
    // Call KIP to get current moderation status
    let mod_status: ModerationStatus = ic_cdk::call(
        kip_canister,
        "get_moderation_status",
        (user,)
    )
    .await
    .map_err(|e| format!("Failed to get status: {:?}", e))?;
    
    // Check if already banned
    if mod_status.is_banned {
        return Err("User is permanently banned".to_string());
    }
    
    // Determine action based on violation history
    let action = determine_lockout_action(&mod_status, &abuse_type);
    
    // Create abuse attempt record
    let attempt = AbuseAttempt {
        timestamp: ic_cdk::api::time(),
        attempt_type: abuse_type.clone(),
        description: description.clone(),
        action_taken: action.to_string(),
    };
    
    // Update KIP with new moderation status
    let updated_status = apply_lockout_action(mod_status, attempt, action);
    
    ic_cdk::call::<_, ()>(
        kip_canister,
        "update_moderation_status",
        (user, updated_status.clone())
    )
    .await
    .map_err(|e| format!("Failed to update: {:?}", e))?;
    
    // If serious, send to admin dashboard
    if action.severity() >= ActionSeverity::Medium {
        send_to_admin_dashboard(user, abuse_type, action).await?;
    }
    
    Ok(format!("User flagged. Action: {:?}", action))
}

fn determine_lockout_action(
    mod_status: &ModerationStatus,
    abuse_type: &AbuseType
) -> LockoutAction {
    let recent_violations = count_recent_violations(mod_status, 86400); // Last 24 hours
    
    match recent_violations {
        0 => LockoutAction::Warning,
        1 => LockoutAction::Cooldown15Min,
        2 => LockoutAction::Lockout24Hr,
        _ => {
            // Check if persistent offender (3+ in a week)
            let weekly_violations = count_recent_violations(mod_status, 604800);
            if weekly_violations >= 3 {
                LockoutAction::PermanentBan
            } else {
                LockoutAction::Lockout24Hr
            }
        }
    }
}

fn apply_lockout_action(
    mut mod_status: ModerationStatus,
    attempt: AbuseAttempt,
    action: LockoutAction
) -> ModerationStatus {
    let now = ic_cdk::api::time();
    
    // Add attempt to history
    mod_status.abuse_attempts.push(attempt.clone());
    mod_status.total_violations += 1;
    
    match action {
        LockoutAction::Warning => {
            mod_status.warnings.push(Warning {
                timestamp: now,
                reason: attempt.description,
                severity: WarningSeverity::Low,
            });
        },
        
        LockoutAction::Cooldown15Min => {
            mod_status.is_locked = true;
            mod_status.lockout_until = Some(now + (15 * 60 * 1_000_000_000)); // 15 min in nanoseconds
            mod_status.lockout_reason = Some("Repeated abuse attempts".to_string());
        },
        
        LockoutAction::Lockout24Hr => {
            mod_status.is_locked = true;
            mod_status.lockout_until = Some(now + (24 * 60 * 60 * 1_000_000_000)); // 24 hours
            mod_status.lockout_reason = Some("Multiple violations".to_string());
        },
        
        LockoutAction::PermanentBan => {
            mod_status.is_banned = true;
            mod_status.ban_reason = Some("Persistent abuse".to_string());
            mod_status.ban_date = Some(now);
        },
    }
    
    mod_status
}

#[update]
async fn check_user_access(user: Principal) -> Result<(), String> {
    // Called by WORK canister before processing request
    
    let kip_canister = route_to_kip_canister(user);
    
    let mod_status: ModerationStatus = ic_cdk::call(
        kip_canister,
        "get_moderation_status",
        (user,)
    )
    .await
    .map_err(|e| format!("Failed to check: {:?}", e))?;
    
    // Check if banned
    if mod_status.is_banned {
        return Err("BANNED|Your account has been permanently suspended. Contact support@tia.icp to appeal.".to_string());
    }
    
    // Check if locked
    if mod_status.is_locked {
        let now = ic_cdk::api::time();
        
        if let Some(lockout_until) = mod_status.lockout_until {
            if now < lockout_until {
                // Still locked
                let remaining_seconds = (lockout_until - now) / 1_000_000_000;
                return Err(format!(
                    "LOCKED|{} seconds|{}",
                    remaining_seconds,
                    mod_status.lockout_reason.unwrap_or("Abuse detected".to_string())
                ));
            } else {
                // Lockout expired - auto-unlock
                let mut updated_status = mod_status.clone();
                updated_status.is_locked = false;
                updated_status.lockout_until = None;
                
                ic_cdk::call::<_, ()>(
                    kip_canister,
                    "update_moderation_status",
                    (user, updated_status)
                )
                .await
                .ok(); // Don't fail if update fails
            }
        }
    }
    
    // User is clean - allow access
    Ok(())
}

#[derive(CandidType, Deserialize, Clone, Debug)]
enum LockoutAction {
    Warning,
    Cooldown15Min,
    Lockout24Hr,
    PermanentBan,
}

impl LockoutAction {
    fn severity(&self) -> ActionSeverity {
        match self {
            LockoutAction::Warning => ActionSeverity::Low,
            LockoutAction::Cooldown15Min => ActionSeverity::Medium,
            LockoutAction::Lockout24Hr => ActionSeverity::High,
            LockoutAction::PermanentBan => ActionSeverity::Critical,
        }
    }
}
