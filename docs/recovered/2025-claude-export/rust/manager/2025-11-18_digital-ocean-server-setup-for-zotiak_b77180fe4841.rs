// kip_canister.rs

#[query]
fn get_moderation_status(user: Principal) -> ModerationStatus {
    USER_DATA.with(|data| {
        let data = data.borrow();
        
        if let Some(user_data) = data.get(&user) {
            user_data.moderation.clone()
        } else {
            // New user - default clean status
            ModerationStatus::default()
        }
    })
}

#[update]
fn update_moderation_status(user: Principal, new_status: ModerationStatus) {
    USER_DATA.with(|data| {
        let mut data = data.borrow_mut();
        
        if let Some(mut user_data) = data.get(&user) {
            user_data.moderation = new_status;
            data.insert(user, user_data);
        }
    });
}

impl Default for ModerationStatus {
    fn default() -> Self {
        ModerationStatus {
            abuse_attempts: vec![],
            total_violations: 0,
            is_locked: false,
            lockout_until: None,
            lockout_reason: None,
            warnings: vec![],
            is_banned: false,
            ban_reason: None,
            ban_date: None,
        }
    }
}
