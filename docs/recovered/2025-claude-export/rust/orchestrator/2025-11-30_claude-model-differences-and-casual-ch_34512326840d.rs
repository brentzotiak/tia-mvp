pub struct Cache {
    responses: HashMap<String, CachedResponse>,
}

pub struct CachedResponse {
    query_hash: String,
    response: String,
    cached_at: u64,
    ttl: u64,  // Time to live
}

impl Cache {
    pub fn get(&self, query: &str) -> Option<String> {
        let hash = self.hash_query(query);
        
        if let Some(cached) = self.responses.get(&hash) {
            if ic_cdk::api::time() - cached.cached_at < cached.ttl {
                return Some(cached.response.clone());
            }
        }
        
        None
    }
    
    pub fn set(&mut self, query: &str, response: String, ttl: u64) {
        let hash = self.hash_query(query);
        
        self.responses.insert(hash, CachedResponse {
            query_hash: hash.clone(),
            response,
            cached_at: ic_cdk::api::time(),
            ttl,
        });
    }
}

// In orchestrator.rs:
// Check cache BEFORE calling Haiku
if let Some(cached) = cache.get(message) {
    return cached;  // FREE! No Haiku call!
}
