// Automatic conversation compression in KIP canister

#[update]
async fn compress_old_conversations() {
    let caller = ic_cdk::caller();
    
    USER_DATA.with(|data| {
        let mut data = data.borrow_mut();
        let mut user_data = data.get(&caller).unwrap();
        
        // Keep last 10 conversations full
        let conversations = &mut user_data.conversations;
        
        if conversations.len() > 10 {
            // Compress older conversations
            for i in 0..(conversations.len() - 10) {
                if !conversations[i].compressed {
                    // Send to Claude for summarization
                    let summary = call_claude_api_for_summary(
                        &conversations[i]
                    ).await;
                    
                    // Replace full conversation with summary
                    conversations[i] = ConversationRecord {
                        id: conversations[i].id,
                        date: conversations[i].date,
                        summary,
                        compressed: true,
                        original_size: conversations[i].size(),
                        compressed_size: summary.len(),
                    };
                    
                    ic_cdk::println!(
                        "Compressed conversation {} from {}KB to {}KB",
                        conversations[i].id,
                        conversations[i].original_size / 1024,
                        conversations[i].compressed_size / 1024
                    );
                }
            }
        }
        
        // Save back to stable memory
        data.insert(caller, user_data);
    });
}

// COMPRESSION STATS:
// Average conversation: ~50KB full text
// Compressed summary: ~2KB
// Savings: 96% space saved!
// 
// Example:
// 1000 conversations = 50MB full
// After compression (keep 10 full):
// = (10 × 50KB) + (990 × 2KB)
// = 500KB + 1,980KB
// = 2.48MB
// 
// Savings: 50MB → 2.5MB = 95% reduction!
