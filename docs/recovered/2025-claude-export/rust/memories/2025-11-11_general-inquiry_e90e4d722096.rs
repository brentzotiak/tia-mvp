// Simple: Each browser session = new conversation window
// When user closes tab/browser and reopens = fresh window

#[update]
fn start_new_conversation() -> String {
    let principal = caller();
    
    // Save current conversation summary before starting new
    USER_MEMORIES.with(|memories| {
        if let Some(memory) = memories.borrow_mut().get_mut(&principal) {
            // Archive current summary to KIP
            if !memory.conversation_summary.is_empty() {
                memory.kip_embeddings.push(MemoryChunk {
                    content: format!("[SUMMARY] {}", memory.conversation_summary),
                    timestamp: ic_cdk::api::time(),
                    embedding: vec![],
                });
            }
            
            // Clear for new conversation
            memory.conversation_summary = String::new();
        }
    });
    
    "New conversation started".to_string()
}
