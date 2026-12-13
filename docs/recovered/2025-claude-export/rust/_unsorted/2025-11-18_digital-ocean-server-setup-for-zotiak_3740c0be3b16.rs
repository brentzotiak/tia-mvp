// KIP stores summaries, not videos!

#[derive(CandidType, Deserialize, Clone)]
struct UserData {
    principal: Principal,
    
    // Existing data
    todos: Vec<TodoItem>,
    conversations: Vec<Conversation>,
    files: Vec<FileMetadata>,
    token_balance: u64,
    
    // NEW: Video conversation summaries (lightweight!)
    video_conversations: Vec<VideoConversationSummary>,
}

#[derive(CandidType, Deserialize, Clone)]
struct VideoConversationSummary {
    id: String,
    timestamp: u64,
    
    // What user said/showed (NO video file!)
    user_transcript: String,          // "Hey Tia, look at this foundation issue..."
    user_visual_summary: String,      // "User showed: warehouse foundation with rebar spacing marked 18in"
    user_intent: String,              // "User wants to verify construction specs"
    
    // Tia's response (NO video file!)
    tia_transcript: String,           // Full text of what Tia said
    tia_response_summary: String,     // "Identified rebar spacing issue, provided calculations"
    documents_referenced: Vec<String>, // ["spec-sheet-4.2.pdf", "calculation-notes.txt"]
    action_taken: Option<String>,     // "Drafted email to contractor"
    
    // Metadata
    tokens_burned: u64,
    tags: Vec<String>,                // ["construction", "warehouse", "foundation"]
}

// ALL TEXT - Super lightweight! ✓
// Searchable, fast, cheap storage!
// User can still search: "What did Tia say about that foundation issue?"
