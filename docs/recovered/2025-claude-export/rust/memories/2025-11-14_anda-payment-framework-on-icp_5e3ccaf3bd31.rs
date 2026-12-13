// KIP Canister - Timer job runs every week
#[ic_cdk::update]
async fn compress_old_memories() {
    let three_months_ago = ic_cdk::api::time() - (90 * 24 * 60 * 60 * 1_000_000_000);
    
    for (principal, memory) in get_all_user_memories().iter_mut() {
        let old_chunks: Vec<_> = memory.kip_embeddings
            .iter()
            .filter(|chunk| chunk.timestamp < three_months_ago)
            .collect();
        
        // Compress every 4 chunks into 1 summary
        if old_chunks.len() >= 4 {
            for batch in old_chunks.chunks(4) {
                let compressed = MemoryChunk {
                    content: format!("[COMPRESSED] {}", summarize_batch(batch)),
                    timestamp: ic_cdk::api::time(),
                    embedding: average_embeddings(batch),
                };
                
                memory.kip_embeddings.push(compressed);
                
                // Remove original chunks
                for chunk in batch {
                    memory.kip_embeddings.retain(|c| c.id != chunk.id);
                }
            }
        }
    }
}
