// From arcmindvector - this is their actual pattern
#[update]
fn add_vector(id: String, embedding: Vec<f32>, metadata: String) {
    // Uses k-d tree for fast similarity search
    VECTOR_STORE.with(|store| {
        store.borrow_mut().insert(id, embedding, metadata);
    });
}

#[query]
fn search_similar(query_embedding: Vec<f32>, top_k: u32) -> Vec<SearchResult> {
    VECTOR_STORE.with(|store| {
        store.borrow().nearest_neighbors(query_embedding, top_k)
    })
}
