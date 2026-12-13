// In KIP Memory Canister - Semantic compression
use ic_cdk_timers::set_timer_interval;
use std::time::Duration;

#[init]
fn init() {
    // Run compression check every week
    set_timer_interval(Duration::from_secs(7 * 24 * 60 * 60), || {
        ic_cdk::spawn(async {
            compress_semantically().await;
        });
    });
}

async fn compress_semantically() {
    USER_MEMORIES.with(|memories| {
        for (principal, memory) in memories.borrow_mut().iter_mut() {
            let chunks = &mut memory.kip_embeddings;
            
            // Group chunks by semantic similarity
            let clusters = cluster_by_similarity(chunks);
            
            for cluster in clusters {
                // Only compress if:
                // 1. Cluster has 4+ similar chunks
                // 2. All chunks are older than 30 days
                // 3. Similarity score > 0.85
                
                if should_compress_cluster(&cluster) {
                    let compressed = compress_cluster(cluster);
                    
                    // Replace original chunks with compressed version
                    chunks.retain(|c| !cluster.contains(&c.id));
                    chunks.push(compressed);
                }
            }
        }
    });
}

fn cluster_by_similarity(chunks: &[MemoryChunk]) -> Vec<Vec<MemoryChunk>> {
    // Use cosine similarity on embeddings
    let mut clusters: Vec<Vec<MemoryChunk>> = Vec::new();
    
    for chunk in chunks {
        let mut added = false;
        
        for cluster in &mut clusters {
            let cluster_center = average_embedding(cluster);
            let similarity = cosine_similarity(&chunk.embedding, &cluster_center);
            
            if similarity > 0.85 {
                cluster.push(chunk.clone());
                added = true;
                break;
            }
        }
        
        if !added {
            clusters.push(vec![chunk.clone()]);
        }
    }
    
    clusters
}

fn should_compress_cluster(cluster: &[MemoryChunk]) -> bool {
    // Criteria for compression
    cluster.len() >= 4 
        && cluster.iter().all(|c| is_older_than_days(c.timestamp, 30))
        && calculate_cluster_similarity(cluster) > 0.85
}

fn compress_cluster(cluster: Vec<MemoryChunk>) -> MemoryChunk {
    let combined_content = cluster.iter()
        .map(|c| c.content.as_str())
        .collect::<Vec<_>>()
        .join("\n---\n");
    
    // Generate summary using LLM
    let summary = generate_summary(&combined_content);
    
    MemoryChunk {
        id: format!("compressed_{}", ic_cdk::api::time()),
        content: format!("[COMPRESSED - {} chunks] {}", cluster.len(), summary),
        embedding: average_embedding(&cluster),
        timestamp: ic_cdk::api::time(),
        relevance_score: cluster.iter().map(|c| c.relevance_score).sum::<f32>() / cluster.len() as f32,
        compressed: true,
        source_chunks: cluster.iter().map(|c| c.id.clone()).collect(),
    }
}
