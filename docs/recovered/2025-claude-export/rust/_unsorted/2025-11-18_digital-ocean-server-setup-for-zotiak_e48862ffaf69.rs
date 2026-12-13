// User data in KIP - now includes video!

#[derive(CandidType, Deserialize, Clone)]
struct UserData {
    principal: Principal,
    
    // Existing data
    todos: Vec<TodoItem>,
    conversations: Vec<Conversation>,
    files: Vec<FileMetadata>,
    token_balance: u64,
    
    // NEW: Video conversations
    video_messages: Vec<VideoMessage>,
    video_storage_used: u64,  // Track storage usage
}

#[derive(CandidType, Deserialize, Clone)]
struct VideoMessage {
    id: String,
    timestamp: u64,
    
    // User's video
    user_video_url: String,      // R2 URL or KIP reference
    user_transcript: String,      // What user said
    user_thumbnail: Vec<u8>,      // Small preview image
    
    // Tia's response
    tia_video_url: String,        // R2 URL or KIP reference  
    tia_transcript: String,       // What Tia said
    tia_thumbnail: Vec<u8>,       // Small preview image
    
    // Metadata
    tokens_burned: u64,
    context_docs: Vec<String>,    // Docs Tia referenced
}

// All stored in KIP! User's conversation history persists! ✓
