// admin_canister.rs

// Log ALL cross-user access attempts
#[update]
fn flag_suspicious_access(
    attempted_by: Principal,
    target_user: Principal
) {
    let event = SecurityEvent {
        timestamp: ic_cdk::api::time(),
        event_type: SecurityEventType::UnauthorizedAccess,
        actor: attempted_by,
        target: Some(target_user),
        description: format!(
            "{} tried to access {}'s data",
            attempted_by.to_text(),
            target_user.to_text()
        ),
        severity: Severity::High,
    };
    
    // Store in admin canister
    SECURITY_EVENTS.with(|events| {
        events.borrow_mut().push(event.clone());
    });
    
    // If serious, auto-lock the user
    if count_recent_attempts(attempted_by) >= 3 {
        auto_lock_user(attempted_by, "Multiple unauthorized access attempts");
    }
    
    // Send to admin dashboard
    notify_admin_dashboard(event);
}
