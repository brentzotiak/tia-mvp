use candid::{CandidType, Decode, Encode, Principal};
use ic_cdk::{query, update};
use ic_cdk_macros::{init, post_upgrade, pre_upgrade};
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap, StableVec};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

type Memory = VirtualMemory<DefaultMemoryImpl>;

// Knowledge Entry Structure
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct KnowledgeEntry {
    pub id: u64,
    pub skill_id: String,
    pub vector: Vec<f32>, // 1536 dimensions (OpenAI text-embedding-3-small)
    pub text: String,
    pub metadata: String, // JSON string with additional data
    pub added_by: Principal,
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

// Skill Metadata
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct SkillMeta {
    pub skill_id: String,
    pub name: String,
    pub description: String,
    pub knowledge_count: u64,
    pub added_at: u64,
}

// Memory Management
thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static KNOWLEDGE: RefCell<StableVec<Vec<u8>, Memory>> = RefCell::new(
        StableVec::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        ).expect("Failed to initialize knowledge")
    );

    static SKILL_INDEX: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static SKILL_META: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static NEXT_ID: RefCell<u64> = RefCell::new(0);
    static ADMIN_PRINCIPAL: RefCell<Option<Principal>> = RefCell::new(None);
}

// Helper functions
fn get_current_time() -> u64 {
    ic_cdk::api::time()
}

fn is_admin(principal: Principal) -> bool {
    ADMIN_PRINCIPAL.with(|ap| {
        ap.borrow().map_or(false, |admin_p| admin_p == principal)
    })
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
    let deployer = ic_cdk::caller();
    ADMIN_PRINCIPAL.with(|ap| {
        *ap.borrow_mut() = Some(deployer);
    });

    NEXT_ID.with(|id| {
        *id.borrow_mut() = 0;
    });
}

// Add skill metadata
#[update]
fn add_skill(
    skill_id: String,
    name: String,
    description: String,
) -> Result<SkillMeta, String> {
    let caller = ic_cdk::caller();

    if !is_admin(caller) {
        return Err("Admin only".to_string());
    }

    let skill_meta = SkillMeta {
        skill_id: skill_id.clone(),
        name,
        description,
        knowledge_count: 0,
        added_at: get_current_time(),
    };

    let encoded = Encode!(&skill_meta).map_err(|e| format!("Encoding error: {}", e))?;

    SKILL_META.with(|meta| {
        meta.borrow_mut().insert(skill_id.as_bytes().to_vec(), encoded);
    });

    Ok(skill_meta)
}

// Add knowledge to a skill
#[update]
fn add_knowledge(
    skill_id: String,
    vector: Vec<f32>,
    text: String,
    metadata: String,
) -> Result<u64, String> {
    let caller = ic_cdk::caller();

    if !is_admin(caller) {
        return Err("Admin only".to_string());
    }

    // Validate vector dimensions
    if vector.len() != 1536 {
        return Err(format!("Invalid vector dimensions: {}. Expected 1536", vector.len()));
    }

    // Check if skill exists
    let skill_exists = SKILL_META.with(|meta| {
        meta.borrow().contains_key(&skill_id.as_bytes().to_vec())
    });

    if !skill_exists {
        return Err("Skill does not exist. Add skill metadata first.".to_string());
    }

    let knowledge_id = NEXT_ID.with(|id| {
        let current_id = *id.borrow();
        *id.borrow_mut() = current_id + 1;
        current_id
    });

    let entry = KnowledgeEntry {
        id: knowledge_id,
        skill_id: skill_id.clone(),
        vector,
        text,
        metadata,
        added_by: caller,
        timestamp: get_current_time(),
    };

    let encoded = Encode!(&entry).map_err(|e| format!("Encoding error: {}", e))?;

    // Store knowledge
    KNOWLEDGE.with(|knowledge| {
        knowledge.borrow_mut().push(&encoded).map_err(|e| format!("Storage error: {:?}", e))
    })?;

    // Update skill index
    let skill_bytes = skill_id.as_bytes().to_vec();
    SKILL_INDEX.with(|index| {
        let mut index_ref = index.borrow_mut();

        let mut skill_entries: Vec<u64> = match index_ref.get(&skill_bytes) {
            Some(encoded_vec) => {
                Decode!(&encoded_vec, Vec<u64>).unwrap_or_default()
            }
            None => vec![],
        };

        skill_entries.push(knowledge_id);

        let encoded_vec = Encode!(&skill_entries)
            .map_err(|e| format!("Encoding error: {}", e))?;

        index_ref.insert(skill_bytes.clone(), encoded_vec);
        Ok::<(), String>(())
    })?;

    // Update skill metadata knowledge count
    SKILL_META.with(|meta| {
        let mut meta_ref = meta.borrow_mut();
        if let Some(encoded) = meta_ref.get(&skill_bytes) {
            if let Ok(mut skill_meta) = Decode!(&encoded, SkillMeta) {
                skill_meta.knowledge_count += 1;
                if let Ok(new_encoded) = Encode!(&skill_meta) {
                    meta_ref.insert(skill_bytes, new_encoded);
                }
            }
        }
    });

    Ok(knowledge_id)
}

// Query knowledge for a specific skill
#[query]
fn query_skill(
    skill_id: String,
    query_vector: Vec<f32>,
    limit: u32,
) -> Result<Vec<SearchResult>, String> {
    // Validate vector dimensions
    if query_vector.len() != 1536 {
        return Err(format!("Invalid query vector dimensions: {}. Expected 1536", query_vector.len()));
    }

    let skill_bytes = skill_id.as_bytes().to_vec();

    // Get skill's knowledge IDs
    let skill_knowledge_ids: Vec<u64> = SKILL_INDEX.with(|index| {
        match index.borrow().get(&skill_bytes) {
            Some(encoded) => Decode!(&encoded, Vec<u64>).unwrap_or_default(),
            None => vec![],
        }
    });

    if skill_knowledge_ids.is_empty() {
        return Ok(vec![]);
    }

    // Calculate similarities for all skill knowledge
    let mut results: Vec<(u64, KnowledgeEntry, f32)> = vec![];

    KNOWLEDGE.with(|knowledge| {
        let knowledge_ref = knowledge.borrow();

        for &entry_id in &skill_knowledge_ids {
            if let Some(encoded) = knowledge_ref.get(entry_id) {
                if let Ok(entry) = Decode!(&encoded, KnowledgeEntry) {
                    let similarity = cosine_similarity(&query_vector, &entry.vector);
                    results.push((entry_id, entry, similarity));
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
        .map(|(id, entry, similarity)| SearchResult {
            id,
            text: entry.text,
            similarity,
            metadata: entry.metadata,
            timestamp: entry.timestamp,
        })
        .collect();

    Ok(top_results)
}

// List all available skills
#[query]
fn list_skills() -> Vec<SkillMeta> {
    let mut skills = vec![];

    SKILL_META.with(|meta| {
        for item in meta.borrow().iter() {
            if let Ok(skill_meta) = Decode!(&item.1, SkillMeta) {
                skills.push(skill_meta);
            }
        }
    });

    skills
}

// Get skill metadata
#[query]
fn get_skill(skill_id: String) -> Result<SkillMeta, String> {
    let skill_bytes = skill_id.as_bytes().to_vec();

    SKILL_META.with(|meta| {
        match meta.borrow().get(&skill_bytes) {
            Some(encoded) => {
                Decode!(&encoded, SkillMeta).map_err(|e| format!("Decoding error: {}", e))
            }
            None => Err("Skill not found".to_string()),
        }
    })
}

// Get knowledge entry by ID
#[query]
fn get_knowledge(id: u64) -> Result<KnowledgeEntry, String> {
    KNOWLEDGE.with(|knowledge| {
        let knowledge_ref = knowledge.borrow();

        match knowledge_ref.get(id) {
            Some(encoded) => {
                Decode!(&encoded, KnowledgeEntry).map_err(|e| format!("Decoding error: {}", e))
            }
            None => Err("Knowledge entry not found".to_string()),
        }
    })
}

// Get total knowledge count
#[query]
fn get_total_knowledge() -> u64 {
    KNOWLEDGE.with(|knowledge| knowledge.borrow().len())
}

// Get total skills count
#[query]
fn get_total_skills() -> u64 {
    SKILL_META.with(|meta| meta.borrow().len())
}

// Get storage stats
#[query]
fn get_stats() -> String {
    let total_knowledge = KNOWLEDGE.with(|k| k.borrow().len());
    let total_skills = SKILL_META.with(|m| m.borrow().len());

    format!(
        "{{\"total_knowledge\":{},\"total_skills\":{}}}",
        total_knowledge, total_skills
    )
}

// Upgrade hooks
#[pre_upgrade]
fn pre_upgrade() {
    // Stable memory persists automatically
}

#[post_upgrade]
fn post_upgrade(admin: Principal) {
    ADMIN_PRINCIPAL.with(|ap| {
        *ap.borrow_mut() = Some(admin);
    });

    // Reconstruct NEXT_ID from existing knowledge
    NEXT_ID.with(|id| {
        let max_id = KNOWLEDGE.with(|knowledge| knowledge.borrow().len());
        *id.borrow_mut() = max_id;
    });
}

// Export Candid interface
ic_cdk::export_candid!();
