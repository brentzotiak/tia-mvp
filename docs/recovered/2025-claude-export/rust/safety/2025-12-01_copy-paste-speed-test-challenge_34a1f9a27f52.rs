// KIP CANISTER - All the heavy lifting happens here

pub mod account_state {
    pub fn check_if_flagged(principal: Principal) -> Result<(), FlagError>;
    pub fn record_flag(violation: ViolationType) -> Result<(), String>;
    pub fn get_account_state(principal: Principal) -> AccountState;
}

pub mod safety {
    pub fn filter_content(message: &str) -> Result<FilteredContent, FlagError>;
    pub fn check_profanity(text: &str) -> bool;
    pub fn check_hate_speech(text: &str) -> bool;
    pub fn detect_pii(text: &str) -> Vec<PiiFound>;
}

pub mod storage_quota {
    pub fn check_quota_before_upload(principal: Principal, file_size: u64) -> Result<(), String>;
    pub fn get_storage_used(principal: Principal) -> u64;
}

pub mod user_data {
    pub fn update_profile(principal: Principal, profile: UserProfile) -> Result<(), String>;
    pub fn export_user_data(principal: Principal) -> Result<CompleteDataExport, String>;
    pub fn delete_account(principal: Principal) -> Result<(), String>;
}

pub mod settings {
    pub fn update_voice_settings(principal: Principal, settings: VoiceSettings) -> Result<(), String>;
    pub fn update_subscription_tier(principal: Principal, tier: SubscriptionTier) -> Result<(), String>;
    pub fn delete_memories_by_range(principal: Principal, range: TimeRange) -> Result<u64, String>;
}

pub mod admin {
    pub fn admin_view_all_flags() -> Vec<FlagRecord>; // admin only
    pub fn admin_ban_user(principal: Principal) -> Result<(), String>; // admin only
    pub fn admin_reset_strikes(principal: Principal) -> Result<(), String>; // admin only
}
