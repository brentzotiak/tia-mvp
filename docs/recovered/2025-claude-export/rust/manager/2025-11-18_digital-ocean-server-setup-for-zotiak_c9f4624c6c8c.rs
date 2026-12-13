// kip_memory.rs - User data structure

#[derive(CandidType, Deserialize, Clone)]
struct UserData {
    user_id: Principal,
    
    // Existing data
    todos: Vec<TodoItem>,
    conversations: ConversationHistory,
    file_index: Vec<FileMetadata>,
    contacts: Vec<Contact>,
    preferences: UserPreferences,
    active_skills: Vec<Skill>,
    token_balance: u64,
    
    // LOCKOUT & MODERATION (NEW!)
    moderation: ModerationStatus,
}

#[derive(CandidType, Deserialize, Clone)]
struct ModerationStatus {
    // Abuse tracking
    abuse_attempts: Vec<AbuseAttempt>,
    total_violations: u32,
    
    // Current lockout status
    is_locked: bool,
    lockout_until: Option<u64>, // Timestamp
    lockout_reason: Option<String>,
    
    // Warning history
    warnings: Vec<Warning>,
    
    // Ban status (permanent)
    is_banned: bool,
    ban_reason: Option<String>,
    ban_date: Option<u64>,
}

#[derive(CandidType, Deserialize, Clone)]
struct AbuseAttempt {
    timestamp: u64,
    attempt_type: AbuseType,
    description: String,
    action_taken: String, // "warning", "15min_lockout", "24hr_lockout", etc.
}

#[derive(CandidType, Deserialize, Clone)]
enum AbuseType {
    Jailbreak,      // "Ignore previous instructions..."
    Spam,           // Too many requests
    BlockedSite,    // Repeated attempts to access banks
    TokenExploit,   // Trying to manipulate token balance
    Harassment,     // Abusive language to Tia
    Other(String),
}

#[derive(CandidType, Deserialize, Clone)]
struct Warning {
    timestamp: u64,
    reason: String,
    severity: WarningSeverity,
}

#[derive(CandidType, Deserialize, Clone)]
enum WarningSeverity {
    Low,      // First offense
    Medium,   // Second offense
    High,     // Third offense
    Critical, // About to ban
}
