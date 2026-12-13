pub fn semantic_search(
    caller: Principal,  // WHO is calling
    query_embedding: Vec<f32>,
    limit: usize
) -> Result<Vec<MemoryResult>, String> {
    // MUST enforce: only return results where record.principal == caller
}
