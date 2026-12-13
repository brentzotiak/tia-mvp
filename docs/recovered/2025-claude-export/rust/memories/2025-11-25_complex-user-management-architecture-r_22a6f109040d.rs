pub fn semantic_search(
    query_embedding: Vec<f32>,
    limit: usize
) -> Result<Vec<MemoryResult>, String> {
    let caller = ic_cdk::caller();  // Get actual caller
    
    // ENFORCE: Only search caller's own memories
    MEMORIES.with(|m| {
        m.borrow()
            .iter()
            .filter(|mem| mem.principal == caller)  // CRITICAL FILTER
            .map(|mem| cosine_similarity(query_embedding, mem.embedding))
            .take(limit)
            .collect()
    })
}
