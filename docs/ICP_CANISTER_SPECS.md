# ICP CANISTER SPECIFICATIONS

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

This document specifies the NEW ICP canisters we need to build for TIA MVP. These canisters integrate with existing infrastructure while providing new functionality.

---

## EXISTING CANISTERS (DO NOT MODIFY)

### Gospel Canister
- **ID:** `tkhlo-syaaa-aaaao-qk34a-cai`
- **Status:** IMMUTABLE - Never modify after launch
- **Purpose:** Core Tia personality, ethical guidelines, communication style
- **Storage:** WASM + Stable Memory
- **Access:** Read-only for system prompt building

### Scripture Canister
- **Status:** Existing - Don't rebuild
- **Purpose:** Updateable behavior extensions, feature updates, bug fixes
- **Storage:** WASM + Stable Memory
- **Access:** Admin-controlled updates

### Manager Canister
- **ID:** `ezilw-jqaaa-aaaad-acvyq-cai`
- **Status:** Existing - Don't rebuild
- **Purpose:** Request routing, load balancing, lockout checks
- **Integration Point:** New canisters register with Manager

### Existing KIP Memory
- **ID:** `yho7h-cyaaa-aaaak-qurfa-cai`
- **Status:** Existing - May need integration updates
- **Purpose:** Original memory storage (to be integrated with new WASM canister)

---

## NEW CANISTERS TO BUILD

### 1. KIP WASM CANISTER

**Purpose:** Memory operations and user data management

**Language:** Rust (compile to WASM)

**Responsibilities:**
- Store user-specific data (profile, settings, permissions)
- Manage user memory chunks (temp + long-term)
- Handle conversation summaries
- File metadata tracking
- Integration/OAuth token storage (encrypted)
- Moderation/violation logs

**Data Structures:**

```rust
// User profile and settings
struct UserData {
    principal: Principal,
    profile: UserProfile,
    token_balance: u64,
    skills_enabled: Vec<String>,
    capabilities: CapabilitySettings,
    integrations: Vec<Integration>,
    local_access: LocalAccessSettings,
    violation_log: Vec<Violation>,
    lockout_until: Option<u64>, // timestamp
    created_at: u64,
}

struct UserProfile {
    name: String,
    timezone: String,
    use_case: String, // "Work", "Personal", "3D Printing", etc.
}

struct CapabilitySettings {
    realistic_voice: bool,
    video_mode: bool,
    photo_creation: bool,
    photo_editing: bool,
}

struct Integration {
    service_id: String, // "gmail", "gdrive", "dmail", etc.
    connected: bool,
    oauth_token: Option<Vec<u8>>, // encrypted
    permissions: Vec<String>,
    folders: Option<Vec<String>>,
    connected_at: u64,
}

struct LocalAccessSettings {
    output_folder: Option<String>,
    input_folder: Option<String>,
    watch_folders: Vec<String>,
    connected_programs: Vec<ProgramConnection>,
}

struct ProgramConnection {
    program_id: String, // "lightburn", "prusaslicer", etc.
    connected: bool,
    permissions: Vec<String>,
}
```

**Key Methods:**

```rust
// User management
pub fn create_user(principal: Principal, profile: UserProfile) -> Result<(), String>
pub fn get_user(principal: Principal) -> Result<UserData, String>
pub fn update_profile(principal: Principal, profile: UserProfile) -> Result<(), String>

// Token management
pub fn get_balance(principal: Principal) -> Result<u64, String>
pub fn add_tokens(principal: Principal, amount: u64) -> Result<(), String>
pub fn deduct_tokens(principal: Principal, amount: u64) -> Result<(), String>

// Settings
pub fn update_skills(principal: Principal, skills: Vec<String>) -> Result<(), String>
pub fn update_capabilities(principal: Principal, caps: CapabilitySettings) -> Result<(), String>

// Integrations
pub fn add_integration(principal: Principal, integration: Integration) -> Result<(), String>
pub fn remove_integration(principal: Principal, service_id: String) -> Result<(), String>
pub fn get_integrations(principal: Principal) -> Result<Vec<Integration>, String>

// Moderation
pub fn log_violation(principal: Principal, violation: Violation) -> Result<(), String>
pub fn set_lockout(principal: Principal, until: u64) -> Result<(), String>
pub fn check_lockout(principal: Principal) -> Result<bool, String>

// Memory operations
pub fn store_memory_chunk(principal: Principal, chunk: MemoryChunk) -> Result<(), String>
pub fn get_recent_memory(principal: Principal, limit: usize) -> Result<Vec<MemoryChunk>, String>
```

**Storage:** Stable Memory (survives upgrades)

**Integration:**
- Manager canister routes requests to this canister
- Vector DB canister queries this for user settings
- Frontend calls this for settings management

---

### 2. VECTOR DB CANISTERS

**Purpose:** Semantic memory and skill knowledge storage

**Language:** Rust (using ANDA LanceDB for ICP)

**Architecture:** Multiple canisters for different purposes

#### 2a. KIP Memory Vector Canister

**Purpose:** Personal semantic memory per user

**Storage Type:** ANDA LanceDB (vector database on ICP)

**Data:**
- User preference embeddings
- Context embeddings (relationships, projects)
- Conversation summaries (vectorized)
- Learned behavior patterns

**Operations:**

```rust
pub fn add_memory(
    principal: Principal,
    text: String,
    embedding: Vec<f32>,
    metadata: HashMap<String, String>
) -> Result<(), String>

pub fn semantic_search(
    principal: Principal,
    query_embedding: Vec<f32>,
    limit: usize
) -> Result<Vec<MemoryResult>, String>

pub fn clear_memory(
    principal: Principal,
    time_range: Option<(u64, u64)>
) -> Result<(), String>
```

**Isolation:** Each user's vectors tagged with Principal ID - queries ONLY return that user's data

**Integration:**
- Digital Ocean bridge generates embeddings (OpenAI API)
- Bridge stores embeddings here
- Bridge queries for relevant context before Claude API call

#### 2b. Skills Vector Canister

**Purpose:** Domain knowledge shared across users

**Storage Type:** ANDA LanceDB

**Data:**
- 3D Printing knowledge embeddings
- Construction PM knowledge embeddings
- Laser cutting knowledge embeddings
- Future skills added by admin

**Operations:**

```rust
pub fn add_skill_knowledge(
    skill_id: String,
    text: String,
    embedding: Vec<f32>,
    admin_principal: Principal
) -> Result<(), String>

pub fn query_skill(
    skill_id: String,
    query_embedding: Vec<f32>,
    limit: usize
) -> Result<Vec<SkillKnowledge>, String>

pub fn list_skills() -> Vec<SkillMeta>
```

**Shared:** All users query same knowledge base - user settings in KIP WASM determine which skills are active

**Integration:**
- Admin uploads skill knowledge via dedicated tool
- Digital Ocean bridge queries enabled skills per user
- Results combined with personal memory for prompt building

#### 2c. User Management Vector Canister (Optional - Post-MVP)

**Purpose:** Analytics and system insights (admin only)

**Storage Type:** ANDA LanceDB

**Data:**
- Usage pattern embeddings (anonymized)
- Popular query patterns
- Skill effectiveness metrics
- System optimization data

**Operations:**

```rust
pub fn analyze_patterns() -> Result<SystemInsights, String>
pub fn skill_popularity() -> Result<Vec<SkillStats>, String>
pub fn optimize_recommendations() -> Result<Vec<Optimization>, String>
```

**Admin Only:** No user-identifiable data

---

## CANISTER INTERACTION FLOW

### User Sends Chat Message

```
1. Frontend → Manager Canister
   - Request includes: Principal ID, message, settings

2. Manager → KIP WASM Canister
   - Check user exists
   - Check lockout status
   - Get token balance
   - Get enabled skills + capabilities

3. Manager → Vector DB Canisters
   - Query KIP Memory (personal context)
   - Query Skills (enabled skills only)

4. Manager → Digital Ocean Bridge
   - Pass: message, user context, skills, Gospel/Scripture
   - Bridge builds combined prompt
   - Bridge calls Claude API

5. Digital Ocean Bridge → Vector DB Canisters
   - Store new memory embedding
   - Update conversation summary

6. Manager → KIP WASM Canister
   - Calculate token cost (based on capabilities used)
   - Deduct tokens
   - Log usage

7. Manager → Frontend
   - Return response
   - Updated token balance
```

---

## DEPLOYMENT REQUIREMENTS

### Build Tools
- Rust toolchain (stable)
- `dfx` (DFINITY SDK)
- `wasm-opt` (optimization)
- ANDA LanceDB libraries for ICP

### Build Commands

```bash
# KIP WASM Canister
cd canisters/kip-wasm
cargo build --target wasm32-unknown-unknown --release
wasm-opt target/wasm32-unknown-unknown/release/kip_wasm.wasm -O3 -o kip_wasm_opt.wasm

# Deploy
dfx deploy kip-wasm --network ic

# Vector DB Canisters
cd canisters/vector-db
cargo build --target wasm32-unknown-unknown --release
wasm-opt target/wasm32-unknown-unknown/release/vector_db.wasm -O3 -o vector_db_opt.wasm

# Deploy
dfx deploy vector-db-memory --network ic
dfx deploy vector-db-skills --network ic
```

### Configuration

```toml
# dfx.json
{
  "canisters": {
    "kip-wasm": {
      "type": "rust",
      "package": "kip_wasm",
      "candid": "canisters/kip-wasm/kip_wasm.did"
    },
    "vector-db-memory": {
      "type": "rust",
      "package": "vector_db_memory",
      "candid": "canisters/vector-db-memory/vector_db_memory.did"
    },
    "vector-db-skills": {
      "type": "rust",
      "package": "vector_db_skills",
      "candid": "canisters/vector-db-skills/vector_db_skills.did"
    }
  }
}
```

---

## INTEGRATION WITH EXISTING MANAGER

### Registration

New canisters must register with Manager canister:

```rust
// Called during deployment
pub fn register_with_manager(
    manager_id: Principal,
    canister_type: String,
    canister_id: Principal
) -> Result<(), String> {
    // Manager adds to routing table
}
```

**Manager routing table updates:**
- KIP WASM: `user_data_canister = <new_canister_id>`
- Vector DB Memory: `memory_canister = <new_canister_id>`
- Vector DB Skills: `skills_canister = <new_canister_id>`

---

## SECURITY CONSIDERATIONS

### Principal Verification
- All methods verify caller Principal
- Users can only access their own data
- Admin methods check against authorized Principal list

### OAuth Token Encryption
- Tokens encrypted with master key before storage
- Decryption only in Digital Ocean bridge (secure environment)
- Never returned to frontend

### Rate Limiting
- Manager enforces rate limits per Principal
- Prevent abuse of vector search operations
- Token deduction before expensive operations

### Stable Memory Management
- Use Stable structures for upgrade persistence
- Careful serialization/deserialization
- Test upgrades on testnet first

---

## TESTING STRATEGY

### Unit Tests (Rust)
```bash
cargo test
```

### Integration Tests
```bash
# Test canister interactions
dfx canister call kip-wasm create_user '(principal "...", record { name = "Test" })'
dfx canister call kip-wasm get_balance '(principal "...")'
```

### Load Testing
- Simulate 100 concurrent users
- Test vector search performance
- Monitor memory usage

---

## MONITORING & MAINTENANCE

### Canister Metrics
- Cycles balance (must stay above threshold)
- Memory usage (stable + heap)
- Request volume
- Error rates

### Upgrade Process
1. Test on local replica
2. Deploy to testnet
3. Verify functionality
4. Deploy to mainnet
5. Monitor for issues

### Backup Strategy
- Export user data periodically
- Snapshot stable memory
- Version control all code

---

## COST ESTIMATES

### Cycles Consumption
- Storage: ~4 cycles per GB per second
- Compute: ~0.4 cycles per instruction
- Update calls: ~590K cycles minimum

### Rough Monthly Costs (1000 users)
- KIP WASM: ~0.5 ICP/month
- Vector DB Memory: ~2 ICP/month (depends on search volume)
- Vector DB Skills: ~0.3 ICP/month (shared across users)

**Total:** ~3 ICP/month (~$30-40 at current prices)

---

## NEXT STEPS

1. Set up Rust canister project structure
2. Implement KIP WASM canister data structures
3. Implement basic CRUD operations
4. Deploy to local replica for testing
5. Integrate with Manager canister
6. Implement Vector DB canisters (ANDA LanceDB)
7. Test end-to-end flow
8. Deploy to IC mainnet
9. Update Digital Ocean bridge to call new canisters

---

*Ready to build these canisters - let's ship it!*
