// From ICP_CANISTER_SPECS.md line 183-192:
pub fn semantic_search(
    principal: Principal,
    query_embedding: Vec<f32>,
    limit: usize
) -> Result<Vec<MemoryResult>, String>  // No caller verification!
