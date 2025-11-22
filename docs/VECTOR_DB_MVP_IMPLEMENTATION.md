# VECTOR DB - MVP IMPLEMENTATION

**Version:** 1.0
**Created:** 2025-11-22
**Approach:** Simple Custom Solution (ICP Stable Structures)

---

## DECISION: SIMPLE CUSTOM VECTOR DB

**Why NOT ANDA-DB:**
- ❌ Too complex to port to ICP (weeks of work)
- ❌ Designed for filesystem/cloud storage
- ❌ Not ICP-native
- ❌ Overkill for MVP

**Why Simple Custom:**
- ✅ Build in 2-3 days
- ✅ 100% ICP-native (stable structures)
- ✅ Good enough for launch (<10K embeddings/user)
- ✅ Linear search = 10-50ms (acceptable)
- ✅ Can optimize later when needed

---

## ARCHITECTURE

### Two Separate Vector DB Canisters

#### 1. Vector DB Memory Canister (Personal)

**Purpose:** User-specific semantic memory

**Storage:**
```rust
use ic_stable_structures::{StableBTreeMap, StableVec};

pub struct MemoryEmbedding {
    pub id: u64,
    pub principal: String,
    pub vector: Vec<f32>,     // 1536 dimensions (OpenAI)
    pub text: String,         // Original text
    pub metadata: String,     // JSON metadata
    pub timestamp: u64,
}

pub struct VectorDBMemory {
    // All embeddings
    embeddings: StableVec<MemoryEmbedding>,
    // Index: principal → [embedding_ids]
    user_index: StableBTreeMap<String, Vec<u64>>,
}
```

**Isolation:** Each user only sees their own embeddings

#### 2. Vector DB Skills Canister (Shared)

**Purpose:** Domain knowledge shared across users

**Storage:**
```rust
pub struct SkillEmbedding {
    pub id: u64,
    pub skill_id: String,     // "3d_printing", "construction_pm"
    pub vector: Vec<f32>,
    pub text: String,
    pub metadata: String,
    pub added_by: String,     // Admin principal
    pub timestamp: u64,
}

pub struct VectorDBSkills {
    // All skill embeddings
    embeddings: StableVec<SkillEmbedding>,
    // Index: skill_id → [embedding_ids]
    skill_index: StableBTreeMap<String, Vec<u64>>,
}
```

**Shared:** All users query same knowledge, filtered by enabled skills

---

## IMPLEMENTATION

### Memory Canister (Complete Code)

```rust
// vector_db_memory/src/lib.rs

use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap, StableVec};
use ic_cdk::{query, update};
use candid::{CandidType, Principal};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(CandidType, Serialize, Deserialize, Clone)]
pub struct Embedding {
    pub id: u64,
    pub principal: String,
    pub vector: Vec<f32>,
    pub text: String,
    pub metadata: String,
    pub timestamp: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone)]
pub struct SearchResult {
    pub similarity: f32,
    pub text: String,
    pub metadata: String,
    pub timestamp: u64,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static EMBEDDINGS: RefCell<StableVec<Embedding, Memory>> = RefCell::new(
        StableVec::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0)))
        ).unwrap()
    );

    static USER_INDEX: RefCell<StableBTreeMap<String, Vec<u64>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1)))
        )
    );
}

// Add new memory
#[update]
fn add_memory(
    principal: Principal,
    vector: Vec<f32>,
    text: String,
    metadata: String
) -> u64 {
    let caller = ic_cdk::caller();

    // Only Manager canister can call this
    // TODO: Verify caller is Manager canister

    EMBEDDINGS.with(|embeddings| {
        USER_INDEX.with(|index| {
            let mut embeddings = embeddings.borrow_mut();
            let mut index = index.borrow_mut();

            let id = embeddings.len();
            let embedding = Embedding {
                id,
                principal: principal.to_string(),
                vector,
                text,
                metadata,
                timestamp: ic_cdk::api::time(),
            };

            embeddings.push(&embedding).unwrap();

            // Update user index
            let principal_str = principal.to_string();
            let mut user_ids = index.get(&principal_str).unwrap_or_default();
            user_ids.push(id);
            index.insert(principal_str, user_ids);

            id
        })
    })
}

// Search user's memories
#[query]
fn search_memory(
    principal: Principal,
    query_vector: Vec<f32>,
    limit: u32
) -> Vec<SearchResult> {
    let principal_str = principal.to_string();

    EMBEDDINGS.with(|embeddings| {
        USER_INDEX.with(|index| {
            let embeddings = embeddings.borrow();
            let index = index.borrow();

            // Get user's embedding IDs
            let user_ids = match index.get(&principal_str) {
                Some(ids) => ids,
                None => return vec![],
            };

            // Calculate similarities
            let mut results = vec![];
            for id in user_ids {
                if let Some(embedding) = embeddings.get(id) {
                    let similarity = cosine_similarity(&query_vector, &embedding.vector);
                    results.push((similarity, embedding));
                }
            }

            // Sort by similarity (descending)
            results.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

            // Return top K
            results.into_iter()
                .take(limit as usize)
                .map(|(similarity, embedding)| SearchResult {
                    similarity,
                    text: embedding.text,
                    metadata: embedding.metadata,
                    timestamp: embedding.timestamp,
                })
                .collect()
        })
    })
}

// Clear user's memories
#[update]
fn clear_memory(principal: Principal, time_range: Option<(u64, u64)>) {
    let principal_str = principal.to_string();

    EMBEDDINGS.with(|embeddings| {
        USER_INDEX.with(|index| {
            let mut embeddings = embeddings.borrow_mut();
            let mut index = index.borrow_mut();

            // Get user's embedding IDs
            let user_ids = match index.get(&principal_str) {
                Some(ids) => ids,
                None => return,
            };

            // Filter by time range if specified
            let ids_to_remove: Vec<u64> = if let Some((start, end)) = time_range {
                user_ids.into_iter()
                    .filter(|&id| {
                        if let Some(emb) = embeddings.get(id) {
                            emb.timestamp >= start && emb.timestamp <= end
                        } else {
                            false
                        }
                    })
                    .collect()
            } else {
                user_ids
            };

            // Mark embeddings as deleted (set principal to empty)
            for id in ids_to_remove {
                if let Some(mut emb) = embeddings.get(id) {
                    emb.principal = String::new();  // Mark as deleted
                    embeddings.set(id, &emb);
                }
            }

            // Clear user index
            index.remove(&principal_str);
        })
    })
}

// Get memory count for user
#[query]
fn get_memory_count(principal: Principal) -> u64 {
    let principal_str = principal.to_string();

    USER_INDEX.with(|index| {
        let index = index.borrow();
        index.get(&principal_str)
            .map(|ids| ids.len() as u64)
            .unwrap_or(0)
    })
}

// Cosine similarity calculation
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if mag_a == 0.0 || mag_b == 0.0 {
        return 0.0;
    }

    dot / (mag_a * mag_b)
}

// Export candid
ic_cdk::export_candid!();
```

### Candid Interface

```candid
// vector_db_memory.did

type Embedding = record {
    id: nat64;
    principal: text;
    vector: vec float32;
    text: text;
    metadata: text;
    timestamp: nat64;
};

type SearchResult = record {
    similarity: float32;
    text: text;
    metadata: text;
    timestamp: nat64;
};

service : {
    add_memory: (principal, vec float32, text, text) -> (nat64);
    search_memory: (principal, vec float32, nat32) -> (vec SearchResult) query;
    clear_memory: (principal, opt record { nat64; nat64 }) -> ();
    get_memory_count: (principal) -> (nat64) query;
}
```

---

## SKILLS CANISTER (Similar Structure)

```rust
// vector_db_skills/src/lib.rs

// Very similar to Memory canister, but:
// - Index by skill_id instead of principal
// - Admin-only add_skill_knowledge method
// - All users can query (no principal restriction)

#[update]
fn add_skill_knowledge(
    skill_id: String,
    vector: Vec<f32>,
    text: String,
    metadata: String
) -> u64 {
    let caller = ic_cdk::caller();

    // Verify caller is admin
    if !is_admin(caller) {
        ic_cdk::trap("Admin only");
    }

    // Same storage logic as Memory canister
    // but indexed by skill_id
}

#[query]
fn query_skill(
    skill_id: String,
    query_vector: Vec<f32>,
    limit: u32
) -> Vec<SearchResult> {
    // No principal restriction - shared knowledge
    // Search only within specified skill_id
}

fn is_admin(caller: Principal) -> bool {
    // Check against admin principal list
    caller.to_string() == "xxxxx-xxxxx-xxxxx-xxxxx-cai"
}
```

---

## INTEGRATION WITH MANAGER

### Manager Canister Flow

```rust
// Manager canister orchestrates Vector DB calls

pub async fn route_chat_request(request: ChatRequest) -> ChatResponse {
    let principal = request.principal;

    // 1. Get user settings (enabled skills)
    let settings = kip_wasm.get_user_settings(principal).await?;

    // 2. Generate query embedding (via bridge)
    let query_embedding = bridge.generate_embedding(&request.message).await?;

    // 3. Search user's memory
    let memory_results = vector_db_memory.search_memory(
        principal,
        query_embedding.clone(),
        5  // Top 5 relevant memories
    ).await?;

    // 4. Query enabled skills
    let mut skills_results = vec![];
    for skill_id in settings.enabled_skills {
        let skill_knowledge = vector_db_skills.query_skill(
            skill_id,
            query_embedding.clone(),
            3  // Top 3 per skill
        ).await?;
        skills_results.extend(skill_knowledge);
    }

    // 5. Build context for Claude
    let context = ChatContext {
        message: request.message,
        user_memory: memory_results,
        skills: skills_results,
    };

    // 6. Send to bridge → Claude API
    let response = bridge.chat(context).await?;

    // 7. Store new memory
    let response_embedding = bridge.generate_embedding(&response.text).await?;
    vector_db_memory.add_memory(
        principal,
        response_embedding,
        format!("Q: {}\nA: {}", request.message, response.text),
        "{}".to_string()  // Empty metadata for now
    ).await?;

    Ok(response)
}
```

---

## DIGITAL OCEAN BRIDGE INTEGRATION

### Embedding Generation

```python
# Backend: Digital Ocean Bridge

import openai

def generate_embedding(text: str) -> list[float]:
    """Generate embedding using OpenAI API"""
    response = openai.Embedding.create(
        model="text-embedding-3-small",  # 1536 dimensions, cheap
        input=text
    )

    embedding = response['data'][0]['embedding']
    return embedding  # List of 1536 floats

# Cost: ~$0.0001 per 1K tokens (very cheap)
```

---

## PERFORMANCE CHARACTERISTICS

### Search Performance (Linear Search)

**Time Complexity:** O(n) where n = number of user's embeddings

**Expected Performance:**
- 100 embeddings: ~5-10ms
- 1,000 embeddings: ~10-50ms
- 10,000 embeddings: ~50-200ms

**Memory Usage:**
- 1 embedding (1536 dimensions): ~6KB
- 1,000 embeddings: ~6MB
- 10,000 embeddings: ~60MB

**Canister Limits:**
- Stable memory: 400GB (plenty)
- Heap memory: 4GB (fine for linear search)

**Optimization Path (Post-MVP):**
- Add HNSW indexing when users have >5K embeddings
- Or when search times exceed 100ms regularly

---

## DEPLOYMENT

### Build Commands

```bash
# Build Memory canister
cd backend/vector-db-memory
cargo build --target wasm32-unknown-unknown --release
wasm-opt target/wasm32-unknown-unknown/release/vector_db_memory.wasm \
  -O3 -o vector_db_memory_opt.wasm

# Build Skills canister
cd backend/vector-db-skills
cargo build --target wasm32-unknown-unknown --release
wasm-opt target/wasm32-unknown-unknown/release/vector_db_skills.wasm \
  -O3 -o vector_db_skills_opt.wasm
```

### Deploy to IC

```bash
# Deploy to mainnet
dfx deploy --network ic vector-db-memory
dfx deploy --network ic vector-db-skills

# Get canister IDs
dfx canister --network ic id vector-db-memory
# Returns: xxxxx-xxxxx-xxxxx-xxxxx-cai

dfx canister --network ic id vector-db-skills
# Returns: yyyyy-yyyyy-yyyyy-yyyyy-cai
```

### Register with Manager

```bash
# Tell Manager about new canisters
dfx canister --network ic call manager register_canister \
  '("vector_db_memory", principal "xxxxx-xxxxx-xxxxx-xxxxx-cai")'

dfx canister --network ic call manager register_canister \
  '("vector_db_skills", principal "yyyyy-yyyyy-yyyyy-yyyyy-cai")'
```

---

## TESTING

### Local Testing

```bash
# Start local replica
dfx start --background --clean

# Deploy locally
dfx deploy vector-db-memory
dfx deploy vector-db-skills

# Test adding memory
dfx canister call vector-db-memory add_memory \
  '(principal "xxxxx-xxxxx", vec { 0.1; 0.2; 0.3 }, "test memory", "{}")'

# Test search
dfx canister call vector-db-memory search_memory \
  '(principal "xxxxx-xxxxx", vec { 0.1; 0.2; 0.3 }, 5)'
```

### Integration Tests

```rust
// tests/integration_test.rs

#[test]
async fn test_add_and_search() {
    let canister = setup_canister().await;
    let principal = Principal::from_text("xxxxx-xxxxx").unwrap();

    // Add embeddings
    let vector1 = vec![0.1, 0.2, 0.3, /* ... 1536 dims */];
    canister.add_memory(principal, vector1, "Hello world".to_string(), "{}".to_string()).await;

    // Search
    let query = vec![0.1, 0.2, 0.3, /* ... */];
    let results = canister.search_memory(principal, query, 5).await;

    assert!(results.len() > 0);
    assert!(results[0].similarity > 0.9);  // Should be very similar
}
```

---

## POST-MVP OPTIMIZATION

### When to Upgrade

**Upgrade to HNSW indexing when:**
- Users have >5,000 embeddings on average
- Search times regularly exceed 100ms
- We have >1,000 active users

### Optimization Options

**Option 1: Add HNSW index**
```rust
use hnsw_rs::prelude::*;

// Build index in heap memory (rebuilds on upgrade)
let mut hnsw = Hnsw::new(16, embeddings.len(), 16, 200, DistCosine);

for (id, embedding) in embeddings.iter() {
    hnsw.insert((&embedding.vector, id));
}

// Search is now O(log n) instead of O(n)
```

**Option 2: Quantize embeddings**
```rust
// Reduce f32 → bfloat16 (50% storage savings)
// Minimal accuracy loss for semantic search
```

**Option 3: Batch queries**
```rust
// Search multiple queries at once
// Amortize iteration costs
```

---

## COSTS

### Cycle Costs

**Storage (Stable Memory):**
- ~4 cycles per GB per second
- 1M embeddings ≈ 6GB ≈ 0.1 ICP/month

**Compute (Queries):**
- Linear search: ~1-10ms CPU time
- Negligible cycle cost compared to storage

**External API (OpenAI Embeddings):**
- $0.0001 per 1K tokens
- ~$0.01 per 100 conversations
- Cheapest part of the system!

---

## SUMMARY

**MVP Vector DB:**
- ✅ Simple, ICP-native, fast to build
- ✅ Good performance for launch users
- ✅ Scales to thousands of embeddings per user
- ✅ Can optimize later when needed

**Build time:** 2-3 days
**Performance:** Acceptable for MVP
**Scalability:** Fine for first 6-12 months

**Ship it! 🚀**
