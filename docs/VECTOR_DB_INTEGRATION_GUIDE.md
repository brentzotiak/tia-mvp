# VECTOR DB INTEGRATION GUIDE

**Version:** 1.0 (UPDATED)
**Created:** 2025-11-22
**Updated:** 2025-11-22

---

## ⚠️ DECISION UPDATE

**ANDA-DB NOT USED FOR MVP**

We're using a **simple custom Vector DB solution** instead. See [VECTOR_DB_MVP_IMPLEMENTATION.md](VECTOR_DB_MVP_IMPLEMENTATION.md) for complete details.

**Why:** ANDA-DB is too complex to port to ICP in 2-week timeline. Simple solution is good enough for launch.

---

## OVERVIEW

How our custom Vector DB canisters integrate with TIA's existing ICP infrastructure.

---

## VECTOR DB ARCHITECTURE

### Two Separate Vector Databases

#### 1. KIP Memory Vector DB (Personal)

**Purpose:** User-specific semantic memory

**What It Stores:**
- User preference embeddings
- Context embeddings (relationships, projects, past conversations)
- Conversation summaries (vectorized for semantic search)
- Learned behavior patterns per user

**Isolation:** Each user's vectors tagged with Principal ID

**Storage:** ANDA LanceDB canister on ICP

#### 2. Skills Vector DB (Shared)

**Purpose:** Domain knowledge shared across all users

**What It Stores:**
- 3D Printing knowledge embeddings
- Construction PM knowledge embeddings
- Laser cutting knowledge embeddings
- Future skills (admin adds over time)

**Shared:** All users query same knowledge base, but only enabled skills

**Storage:** ANDA LanceDB canister on ICP

---

## INTEGRATION FLOW

### Complete Request Flow with Vector DBs

```
USER SENDS MESSAGE
        ↓
FRONTEND (React)
        ↓
MANAGER CANISTER (ICP)
├─ Check user status (lockout, balance)
├─ Route to KIP WASM (get user settings, enabled skills)
│       ↓
├─ Query VECTOR DB MEMORY (user's semantic memory)
│   └─ "Find relevant context for this message"
│       ↓
├─ Query VECTOR DB SKILLS (enabled skills only)
│   └─ "Find relevant knowledge from enabled skills"
│       ↓
└─ Send to DIGITAL OCEAN BRIDGE
        ↓
DIGITAL OCEAN BRIDGE (Flask)
├─ Load Gospel (from Gospel canister)
├─ Load Scripture (from Scripture canister)
├─ Receive user memory (from Vector DB Memory)
├─ Receive skills knowledge (from Vector DB Skills)
├─ Build combined prompt:
│   - Gospel
│   - Scripture
│   - User memory context
│   - Skills knowledge
│   - Current message
│       ↓
├─ Call ANTHROPIC API (Claude)
│       ↓
├─ Get response
│       ↓
├─ Generate embedding of new context (OpenAI Embeddings API)
│       ↓
└─ Store new embedding in VECTOR DB MEMORY
        ↓
MANAGER CANISTER
├─ Deduct tokens from user balance
├─ Return response to frontend
        ↓
USER SEES RESPONSE
```

---

## EMBEDDING GENERATION

### Digital Ocean Bridge Responsibility

**Bridge generates embeddings for:**
- New conversation turns
- User context updates
- Memory chunks

**Using OpenAI Embeddings API:**

```python
# Backend: Digital Ocean Bridge
import openai

def generate_embedding(text: str) -> list[float]:
    """Generate embedding vector for text"""
    response = openai.Embedding.create(
        model="text-embedding-3-small",  # 1536 dimensions
        input=text
    )

    embedding = response['data'][0]['embedding']
    return embedding  # Returns list of 1536 floats

# After Claude responds
async def store_memory(principal: str, message: str, response: str):
    # Combine for context
    context = f"User: {message}\nTia: {response}"

    # Generate embedding
    embedding = generate_embedding(context)

    # Store in Vector DB Memory canister
    await vector_db_memory.add_memory(
        principal=principal,
        text=context,
        embedding=embedding,
        metadata={
            'timestamp': time.time(),
            'message_type': 'conversation',
        }
    )
```

---

## VECTOR DB CANISTER METHODS

### KIP Memory Vector DB Canister

```rust
use anda_lancedb::LanceDB;

pub struct VectorDBMemory {
    db: LanceDB,
}

impl VectorDBMemory {
    // Add new memory
    pub fn add_memory(
        &mut self,
        principal: Principal,
        text: String,
        embedding: Vec<f32>,  // 1536 dimensions
        metadata: HashMap<String, String>
    ) -> Result<(), String> {
        // Tag with principal for isolation
        let mut meta = metadata.clone();
        meta.insert("principal".to_string(), principal.to_string());

        self.db.insert(embedding, text, meta)?;
        Ok(())
    }

    // Semantic search for user's memories
    pub fn search_memory(
        &self,
        principal: Principal,
        query_embedding: Vec<f32>,
        limit: usize
    ) -> Result<Vec<MemoryResult>, String> {
        // Search with principal filter (isolation)
        let results = self.db.search(
            query_embedding,
            limit,
            Some(vec![("principal", principal.to_string())])
        )?;

        Ok(results)
    }

    // Clear user's memory (from settings)
    pub fn clear_memory(
        &mut self,
        principal: Principal,
        time_range: Option<(u64, u64)>
    ) -> Result<(), String> {
        // Delete all vectors tagged with this principal
        self.db.delete_where(vec![
            ("principal", principal.to_string())
        ])?;

        Ok(())
    }
}

pub struct MemoryResult {
    pub text: String,
    pub similarity: f32,  // 0.0 to 1.0
    pub metadata: HashMap<String, String>,
}
```

### Skills Vector DB Canister

```rust
pub struct VectorDBSkills {
    db: LanceDB,
}

impl VectorDBSkills {
    // Admin adds skill knowledge
    pub fn add_skill_knowledge(
        &mut self,
        caller: Principal,
        skill_id: String,
        text: String,
        embedding: Vec<f32>
    ) -> Result<(), String> {
        if !is_admin(caller) {
            return Err("Admin only".to_string());
        }

        let metadata = HashMap::from([
            ("skill_id".to_string(), skill_id),
            ("added_by".to_string(), caller.to_string()),
            ("added_at".to_string(), ic_cdk::api::time().to_string()),
        ]);

        self.db.insert(embedding, text, metadata)?;
        Ok(())
    }

    // Query specific skill
    pub fn query_skill(
        &self,
        skill_id: String,
        query_embedding: Vec<f32>,
        limit: usize
    ) -> Result<Vec<SkillKnowledge>, String> {
        let results = self.db.search(
            query_embedding,
            limit,
            Some(vec![("skill_id", skill_id)])
        )?;

        Ok(results)
    }

    // List all available skills
    pub fn list_skills(&self) -> Vec<SkillMeta> {
        // Get unique skill_ids from database
        self.db.get_unique_values("skill_id")
    }
}
```

---

## INTEGRATION WITH MANAGER CANISTER

### Manager Routes to Vector DBs

```rust
// Manager canister orchestrates all calls

pub async fn route_chat_request(
    request: ChatRequest
) -> Result<ChatResponse, String> {
    let principal = request.principal;

    // 1. Get user settings from KIP WASM
    let user_settings = kip_wasm.get_user_settings(principal).await?;

    // 2. Generate query embedding (via bridge)
    let query_embedding = bridge.generate_embedding(request.message).await?;

    // 3. Search user's personal memory
    let user_memory = vector_db_memory.search_memory(
        principal,
        query_embedding.clone(),
        5  // Top 5 relevant memories
    ).await?;

    // 4. Query enabled skills
    let mut skills_knowledge = Vec::new();
    for skill_id in user_settings.enabled_skills {
        let skill_results = vector_db_skills.query_skill(
            skill_id,
            query_embedding.clone(),
            3  // Top 3 per skill
        ).await?;

        skills_knowledge.extend(skill_results);
    }

    // 5. Send everything to bridge for Claude API call
    let response = bridge.chat(ChatContext {
        message: request.message,
        user_memory: user_memory,
        skills_knowledge: skills_knowledge,
        settings: user_settings,
    }).await?;

    // 6. Store new memory
    let response_embedding = bridge.generate_embedding(&response.text).await?;
    vector_db_memory.add_memory(
        principal,
        format!("Q: {}\nA: {}", request.message, response.text),
        response_embedding,
        HashMap::new()
    ).await?;

    Ok(response)
}
```

---

## ADMIN DASHBOARD INTEGRATION

### Admin Dashboard Access

**Separate from Main App:**

```
Main App (Browser, Chat, Files, Software, Scripture)
        │
        └─ Header: [⚙️ Settings] [✨💖 Tia] [👑 Admin Dashboard] [🚪 Logout]
                                                    ↑
                                                    │
                                            CLICK HERE
                                                    ↓
                                            Admin Dashboard
                                            (Separate page/modal)
```

**Admin Dashboard Features:**

```javascript
// AdminDashboard.jsx
function AdminDashboard() {
  const [stats, setStats] = useState({});
  const [flaggedUsers, setFlaggedUsers] = useState([]);
  const [vectorDBStats, setVectorDBStats] = useState({});

  return (
    <div className="admin-dashboard">
      <h1>👑 Admin Dashboard</h1>

      {/* System Overview */}
      <div className="stats-grid">
        <StatCard title="Total Users" value={stats.total_users} />
        <StatCard title="Active Today" value={stats.active_today} />
        <StatCard title="Revenue (30d)" value={`$${stats.revenue_30d}`} />
        <StatCard title="Token Balance (all)" value={stats.total_tokens} />
      </div>

      {/* Vector DB Stats ⭐ NEW */}
      <div className="vector-db-section">
        <h2>📊 Vector Database Stats</h2>
        <div className="db-stats">
          <div>
            <h3>Memory DB</h3>
            <p>Total Embeddings: {vectorDBStats.memory_count}</p>
            <p>Storage Used: {vectorDBStats.memory_storage_gb} GB</p>
            <p>Avg Query Time: {vectorDBStats.memory_query_ms} ms</p>
          </div>
          <div>
            <h3>Skills DB</h3>
            <p>Total Skills: {vectorDBStats.skills_count}</p>
            <p>Total Knowledge: {vectorDBStats.knowledge_count} entries</p>
            <p>Avg Query Time: {vectorDBStats.skills_query_ms} ms</p>
          </div>
        </div>
      </div>

      {/* Flagged Users */}
      <div className="flagged-section">
        <h2>🚨 Flagged Users</h2>
        <table>
          <thead>
            <tr>
              <th>Email</th>
              <th>Strikes</th>
              <th>Last Violation</th>
              <th>Locked Until</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {flaggedUsers.map(user => (
              <tr key={user.principal}>
                <td>{user.email}</td>
                <td>{user.strike_count}</td>
                <td>{user.last_violation_type}</td>
                <td>{formatTime(user.lockout_until)}</td>
                <td>
                  <button onClick={() => viewDetails(user)}>Details</button>
                  <button onClick={() => extendLockout(user)}>Extend</button>
                  <button onClick={() => clearViolations(user)}>Clear</button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {/* User Management */}
      <div className="user-management">
        <h2>👥 User Management</h2>
        <input
          type="search"
          placeholder="Search users..."
          onChange={searchUsers}
        />
        <UserTable users={allUsers} />
      </div>

      {/* Revenue & Tax */}
      <div className="revenue-section">
        <h2>💰 Revenue & Tax Reports</h2>
        <button onClick={downloadTaxReport}>Download Tax Report</button>
        <button onClick={viewPurchaseHistory}>View All Purchases</button>
      </div>

      {/* System Health */}
      <div className="system-health">
        <h2>🏥 System Health</h2>
        <CanisterHealth canister="Gospel" cycles={gospelCycles} />
        <CanisterHealth canister="Scripture" cycles={scriptureCycles} />
        <CanisterHealth canister="Manager" cycles={managerCycles} />
        <CanisterHealth canister="KIP WASM" cycles={kipWasmCycles} />
        <CanisterHealth canister="Vector DB Memory" cycles={vectorMemoryCycles} />
        <CanisterHealth canister="Vector DB Skills" cycles={vectorSkillsCycles} />
        <BridgeHealth url="138.197.211.87:5000" status={bridgeStatus} />
      </div>
    </div>
  );
}
```

**Admin Dashboard Canister Methods:**

```rust
// Admin-only canister methods

pub fn admin_get_system_stats(caller: Principal) -> Result<SystemStats, String> {
    if !is_admin(caller) { return Err("Unauthorized".to_string()); }

    Ok(SystemStats {
        total_users: get_user_count(),
        active_today: get_active_users_today(),
        revenue_30d: get_revenue_last_30_days(),
        total_tokens: get_total_token_balance(),
        vector_db_stats: get_vector_db_stats(),
    })
}

pub fn admin_get_flagged_users(caller: Principal) -> Result<Vec<FlaggedUser>, String> {
    if !is_admin(caller) { return Err("Unauthorized".to_string()); }

    // Get all users with violations
    let users = get_users_with_violations();
    Ok(users)
}

pub fn admin_get_vector_db_stats(caller: Principal) -> Result<VectorDBStats, String> {
    if !is_admin(caller) { return Err("Unauthorized".to_string()); }

    Ok(VectorDBStats {
        memory_count: vector_db_memory.get_embedding_count(),
        memory_storage_gb: vector_db_memory.get_storage_usage(),
        memory_query_ms: vector_db_memory.get_avg_query_time(),
        skills_count: vector_db_skills.get_skill_count(),
        knowledge_count: vector_db_skills.get_knowledge_count(),
        skills_query_ms: vector_db_skills.get_avg_query_time(),
    })
}
```

---

## ADMIN ACCESS TO DASHBOARD

### How Admin Accesses Dashboard

**Option 1: Header Button**
```javascript
// Main app header (only visible to admin)
{isAdmin && (
  <button onClick={() => navigate('/admin/dashboard')}>
    👑 Admin Dashboard
  </button>
)}
```

**Option 2: Dedicated Route**
```javascript
// router.jsx
{
  path: '/admin/dashboard',
  element: <ProtectedAdminRoute><AdminDashboard /></ProtectedAdminRoute>
}

// ProtectedAdminRoute component
function ProtectedAdminRoute({ children }) {
  const { isAdmin } = useAuth();

  if (!isAdmin) {
    return <Navigate to="/app" />;
  }

  return children;
}
```

**Option 3: Settings Link**
```javascript
// In Settings panel (admin only section at bottom)
{isAdmin && (
  <div className="admin-section">
    <hr />
    <h3>Admin Tools</h3>
    <button onClick={() => navigate('/admin/dashboard')}>
      Open Admin Dashboard
    </button>
  </div>
)}
```

---

## COST TRACKING

### Vector DB Costs

**Storage:**
- ~4 cycles per GB per second (ICP)
- Embeddings are small (~6KB each for 1536 dimensions)
- 1M embeddings ≈ 6GB ≈ 0.1 ICP/month

**Queries:**
- Semantic search ~1-10ms per query
- Negligible compute cost

**Embedding Generation (OpenAI):**
- $0.0001 per 1K tokens
- ~1 cent per 100 conversations

**Total cost is LOW compared to Claude API calls**

---

## NEXT STEPS

1. Deploy ANDA LanceDB canisters
2. Implement embedding generation in bridge
3. Connect Manager to Vector DBs
4. Test semantic search
5. Build Admin Dashboard
6. Monitor performance

---

**Vector DB integration = Powerful semantic memory + skills at low cost! 🚀**
