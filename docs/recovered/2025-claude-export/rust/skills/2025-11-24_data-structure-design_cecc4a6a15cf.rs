// Principal-level data structure

#[derive(CandidType, Deserialize, Serialize)]
struct UserData {
    principal: Principal,
    created_at: u64,
    updated_at: u64,
    
    // Profile (Tab 1)
    profile: Profile,
    
    // Tier (Tab 3)
    daily_tier: Tier,  // Standard, Enhanced, Pro
    tier_changed_at: u64,
    
    // Capabilities (Tab 6) - what's enabled within their tier
    capabilities_enabled: CapabilitySettings,
    
    // Skills (Tab 5)
    skills_enabled: Vec<SkillId>,
    
    // Integrations (Tab 7)
    integrations: Vec<Integration>,
    
    // Local Access (Tab 8)
    local_access: LocalAccessSettings,
    
    // Updates installed (Tab 4)
    installed_updates: Vec<UpdateId>,
    base_version: String,
    
    // Violation tracking
    violation_log: Vec<Violation>,
    lockout_until: Option<u64>,
}

#[derive(CandidType, Deserialize, Serialize)]
struct Profile {
    name: String,
    email: String,
    timezone: String,
    use_case: Option<String>,
}

#[derive(CandidType, Deserialize, Serialize)]
enum Tier {
    Standard,  // 1 TIA/day
    Enhanced,  // 2 TIA/day
    Pro,       // 3 TIA/day
}

#[derive(CandidType, Deserialize, Serialize)]
struct CapabilitySettings {
    voice_input: bool,           // Whisper STT
    voice_output_standard: bool, // Edge TTS (always true for all)
    voice_output_premium: bool,  // ElevenLabs
    photo_creation: bool,        // DALL-E
    photo_editing: bool,         // Stability AI
    video_responses: bool,       // ElevenLabs video
    video_messaging: bool,       // Full video back/forth
}
