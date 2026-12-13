// Every 3 months, compress old memories
#[update]
async fn compress_old_memories() {
    let three_months_ago = ic_cdk::api::time() - (90 * 24 * 60 * 60 * 1_000_000_000);
    
    USER_MEMORIES.with(|memories| {
        for (_, memory) in memories.borrow_mut().iter_mut() {
            // Find chunks older than 3 months
            let old_chunks: Vec<_> = memory.kip_embeddings
                .iter()
                .filter(|chunk| chunk.timestamp < three_months_ago)
                .cloned()
                .collect();
            
            if old_chunks.len() >= 4 {
                // Compress every 4 chunks into 1 summary chunk
                let compressed = compress_chunks(&old_chunks);
                
                // Remove old chunks
                memory.kip_embeddings.retain(|c| c.timestamp >= three_months_ago);
                
                // Add compressed version
                memory.kip_embeddings.push(compressed);
            }
        }
    });
}

fn compress_chunks(chunks: &[MemoryChunk]) -> MemoryChunk {
    // Combine 4 chunks into 1 summary
    let combined = chunks.iter()
        .map(|c| c.content.as_str())
        .collect::<Vec<_>>()
        .join("\n---\n");
    
    MemoryChunk {
        content: format!("[COMPRESSED] {}", summarize(&combined)),
        timestamp: ic_cdk::api::time(),
        embedding: average_embeddings(chunks),
    }
}
