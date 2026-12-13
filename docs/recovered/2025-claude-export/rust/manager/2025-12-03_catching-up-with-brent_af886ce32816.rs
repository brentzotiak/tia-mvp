// === CANISTER STATE ===

type SessionKey = String;

#[derive(CandidType, Deserialize, Clone)]
pub struct SessionData {
    key: SessionKey,
    state: SessionState,
    consultation: Vec<Message>,
    script: Option<String>,
    audio_params: Option<AudioProfile>,
    voice_url: Option<String>,  // ElevenLabs URL, 24hr expiry
    created_at: u64,
    expires_at: u64,
}

#[derive(CandidType, Deserialize, Clone)]
pub enum SessionState {
    Created,        // Key valid, unused
    InConsultation, // User chatting
    Generating,     // Voice rendering (ElevenLabs processing)
    Ready,          // Voice ready, can play/download
    Consumed,       // User downloaded, session complete
}

thread_local! {
    static SESSIONS: RefCell<StableBTreeMap<SessionKey, SessionData, Memory>> 
        = RefCell::new(StableBTreeMap::init(...));
}

// === API ===

#[update]
fn start_session(key: SessionKey) -> Result<(), String> {
    // Validate key exists and unused
    // Create SessionData with state: Created
    // Return success
}

#[update]
fn send_message(key: SessionKey, message: String) -> Result<String, String> {
    // Look up session by key
    // Append user message to conversation
    // Call Sonnet API with conversation
    // Return assistant response
}

#[update]
async fn generate_session(key: SessionKey) -> Result<(), String> {
    // Mark session as Generating
    // Generate script (Sonnet)
    // Call ElevenLabs (voice)
    // Store voice_url temporarily
    // Mark session as Ready
}

#[query]
fn check_status(key: SessionKey) -> Result<SessionState, String> {
    // Return current state
    // For polling during generation
}

#[query]
fn get_download(key: SessionKey) -> Result<DownloadPackage, String> {
    // Return: voice_url, script, audio_params
    // Mark session as Consumed
    // ONE TIME ONLY
}

#[heartbeat]
fn cleanup_old_sessions() {
    // Delete sessions > 24hr old
    // Delete voice URLs (ElevenLabs cleanup)
}
