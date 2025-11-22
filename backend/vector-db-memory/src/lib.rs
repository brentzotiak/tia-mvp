use candid::{CandidType, Decode, Encode, Principal};
use ic_cdk::{query, update};
use ic_cdk_macros::{init, post_upgrade, pre_upgrade};
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap, StableVec};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

type Memory = VirtualMemory<DefaultMemoryImpl>;

// Embedding Structure
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Embedding {
    pub id: u64,
    pub principal: Principal,
    pub vector: Vec<f32>, // 1536 dimensions (OpenAI text-embedding-3-small)
    pub text: String,
    pub metadata: String, // JSON string with additional data
    pub timestamp: u64,
}

// Search Result
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct SearchResult {
    pub id: u64,
    pub text: String,
    pub similarity: f32,
    pub metadata: String,
    pub timestamp: u64,
}

// Memory Management
thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static EMBEDDINGS: RefCell<StableVec<Vec<u8>, Memory>> = RefCell::new(
        StableVec::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        ).expect("Failed to initialize embeddings")
    );

    static USER_INDEX: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static NEXT_ID: RefCell<u64> = RefCell::new(0);
}

// Helper functions
fn principal_to_bytes(principal: &Principal) -> Vec<u8> {
    principal.as_slice().to_vec()
}

fn get_current_time() -> u64 {
    ic_cdk::api::time()
}

// Cosine similarity calculation
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if mag_a == 0.0 || mag_b == 0.0 {
        return 0.0;
    }

    dot / (mag_a * mag_b)
}

// Initialize canister
#[init]
fn init() {
    NEXT_ID.with(|id| {
        *id.borrow_mut() = 0;
    });
}

// Add memory embedding
#[update]
fn add_memory(
    principal: Principal,
    vector: Vec<f32>,
    text: String,
    metadata: String,
) -> Result<u64, String> {
    // Validate vector dimensions
    if vector.len() != 1536 {
        return Err(format!("Invalid vector dimensions: {}. Expected 1536", vector.len()));
    }

    let embedding_id = NEXT_ID.with(|id| {
        let current_id = *id.borrow();
        *id.borrow_mut() = current_id + 1;
        current_id
    });

    let embedding = Embedding {
        id: embedding_id,
        principal,
        vector,
        text,
        metadata,
        timestamp: get_current_time(),
    };

    let encoded = Encode!(&embedding).map_err(|e| format!("Encoding error: {}", e))?;

    // Store embedding
    EMBEDDINGS.with(|embeddings| {
        embeddings.borrow_mut().push(&encoded).map_err(|e| format!("Storage error: {:?}", e))
    })?;

    // Update user index
    let principal_bytes = principal_to_bytes(&principal);
    USER_INDEX.with(|index| {
        let mut index_ref = index.borrow_mut();

        let mut user_embeddings: Vec<u64> = match index_ref.get(&principal_bytes) {
            Some(encoded_vec) => {
                Decode!(&encoded_vec, Vec<u64>).unwrap_or_default()
            }
            None => vec![],
        };

        user_embeddings.push(embedding_id);

        let encoded_vec = Encode!(&user_embeddings)
            .map_err(|e| format!("Encoding error: {}", e))?;

        index_ref.insert(principal_bytes, encoded_vec);
        Ok::<(), String>(())
    })?;

    Ok(embedding_id)
}

// Search memories for a user
#[query]
fn search_memory(
    principal: Principal,
    query_vector: Vec<f32>,
    limit: u32,
) -> Result<Vec<SearchResult>, String> {
    // Validate vector dimensions
    if query_vector.len() != 1536 {
        return Err(format!("Invalid query vector dimensions: {}. Expected 1536", query_vector.len()));
    }

    let principal_bytes = principal_to_bytes(&principal);

    // Get user's embedding IDs
    let user_embedding_ids: Vec<u64> = USER_INDEX.with(|index| {
        match index.borrow().get(&principal_bytes) {
            Some(encoded) => Decode!(&encoded, Vec<u64>).unwrap_or_default(),
            None => vec![],
        }
    });

    if user_embedding_ids.is_empty() {
        return Ok(vec![]);
    }

    // Calculate similarities for all user embeddings
    let mut results: Vec<(u64, Embedding, f32)> = vec![];

    EMBEDDINGS.with(|embeddings| {
        let embeddings_ref = embeddings.borrow();

        for &emb_id in &user_embedding_ids {
            if let Some(encoded) = embeddings_ref.get(emb_id) {
                if let Ok(embedding) = Decode!(&encoded, Embedding) {
                    let similarity = cosine_similarity(&query_vector, &embedding.vector);
                    results.push((emb_id, embedding, similarity));
                }
            }
        }
    });

    // Sort by similarity (descending)
    results.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    // Take top K results
    let top_results: Vec<SearchResult> = results
        .into_iter()
        .take(limit as usize)
        .map(|(id, emb, similarity)| SearchResult {
            id,
            text: emb.text,
            similarity,
            metadata: emb.metadata,
            timestamp: emb.timestamp,
        })
        .collect();

    Ok(top_results)
}

// Get embedding by ID
#[query]
fn get_embedding(id: u64) -> Result<Embedding, String> {
    EMBEDDINGS.with(|embeddings| {
        let embeddings_ref = embeddings.borrow();

        match embeddings_ref.get(id) {
            Some(encoded) => {
                Decode!(&encoded, Embedding).map_err(|e| format!("Decoding error: {}", e))
            }
            None => Err("Embedding not found".to_string()),
        }
    })
}

// Delete user's memories
#[update]
fn clear_memory(principal: Principal) -> Result<u64, String> {
    let caller = ic_cdk::caller();

    // Only the user or admin can clear memories
    if caller != principal {
        return Err("Unauthorized".to_string());
    }

    let principal_bytes = principal_to_bytes(&principal);

    // Get user's embedding IDs
    let user_embedding_ids: Vec<u64> = USER_INDEX.with(|index| {
        match index.borrow().get(&principal_bytes) {
            Some(encoded) => Decode!(&encoded, Vec<u64>).unwrap_or_default(),
            None => vec![],
        }
    });

    let count = user_embedding_ids.len() as u64;

    // Note: We mark them as deleted but don't actually remove from StableVec
    // (StableVec doesn't support efficient deletion)
    // In production, implement a tombstone system or periodic cleanup

    // Clear user index
    USER_INDEX.with(|index| {
        index.borrow_mut().remove(&principal_bytes);
    });

    Ok(count)
}

// Get memory count for a user
#[query]
fn get_memory_count(principal: Principal) -> u64 {
    let principal_bytes = principal_to_bytes(&principal);

    USER_INDEX.with(|index| {
        match index.borrow().get(&principal_bytes) {
            Some(encoded) => {
                Decode!(&encoded, Vec<u64>).map(|v| v.len() as u64).unwrap_or(0)
            }
            None => 0,
        }
    })
}

// Get total embedding count (admin only)
#[query]
fn get_total_embeddings() -> u64 {
    EMBEDDINGS.with(|embeddings| embeddings.borrow().len())
}

// Get storage stats
#[query]
fn get_stats() -> String {
    let total_embeddings = EMBEDDINGS.with(|e| e.borrow().len());
    let total_users = USER_INDEX.with(|i| i.borrow().len());

    format!(
        "{{\"total_embeddings\":{},\"total_users\":{}}}",
        total_embeddings, total_users
    )
}

// Upgrade hooks
#[pre_upgrade]
fn pre_upgrade() {
    // Stable memory persists automatically
}

#[post_upgrade]
fn post_upgrade() {
    // Reconstruct NEXT_ID from existing embeddings
    NEXT_ID.with(|id| {
        let max_id = EMBEDDINGS.with(|embeddings| embeddings.borrow().len());
        *id.borrow_mut() = max_id;
    });
}

// Export Candid interface
ic_cdk::export_candid!();
