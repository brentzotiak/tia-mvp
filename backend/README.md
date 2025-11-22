# TIA MVP - Backend Canisters

Complete ICP canister implementation for TIA MVP.

## Canisters

### 1. KIP WASM (Temporary Storage)
- **Purpose:** User data and temporary session storage
- **Location:** `backend/kip-wasm/`
- **Features:**
  - User profile management
  - Token balance tracking
  - Skills enabled list
  - Capability settings
  - Integration management
  - Violation tracking & lockout system
  - Admin distinction

### 2. Vector DB Memory (Personal Memory)
- **Purpose:** User-specific semantic memory storage
- **Location:** `backend/vector-db-memory/`
- **Features:**
  - 1536-dimension vector embeddings (OpenAI compatible)
  - Cosine similarity search
  - Per-user isolation
  - Efficient indexing

### 3. Vector DB Skills (Shared Knowledge)
- **Purpose:** Domain knowledge shared across all users
- **Location:** `backend/vector-db-skills/`
- **Features:**
  - Skill-based knowledge organization
  - Admin-only knowledge addition
  - Semantic search per skill
  - Metadata management

## Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add wasm32 target
rustup target add wasm32-unknown-unknown

# Install dfx (Internet Computer SDK)
sh -ci "$(curl -fsSL https://sdk.dfinity.org/install.sh)"

# Install ic-wasm (optional, for optimization)
cargo install ic-wasm
```

## Development

### Build All Canisters

```bash
# From project root
dfx build
```

### Build Individual Canister

```bash
dfx build kip-wasm
dfx build vector-db-memory
dfx build vector-db-skills
```

### Generate Candid Interfaces

```bash
# Candid files are auto-generated during build
# Located in:
# - backend/kip-wasm/kip-wasm.did
# - backend/vector-db-memory/vector-db-memory.did
# - backend/vector-db-skills/vector-db-skills.did
```

## Local Testing

### Start Local Replica

```bash
dfx start --clean --background
```

### Deploy Locally

```bash
# Using deployment script
./scripts/deploy-local.sh

# Or manually
ADMIN=$(dfx identity get-principal)
dfx deploy kip-wasm --argument "(principal \"$ADMIN\")"
dfx deploy vector-db-memory
dfx deploy vector-db-skills --argument "(principal \"$ADMIN\")"
```

### Test Canister Methods

```bash
# KIP WASM Tests
dfx canister call kip-wasm get_user_count
dfx canister call kip-wasm create_user '(record { name = "Test User"; email = opt "test@example.com"; timezone = "America/New_York"; use_case = "testing"; created_at = 0 })'
dfx canister call kip-wasm get_user "(principal \"$(dfx identity get-principal)\")"

# Vector DB Memory Tests
dfx canister call vector-db-memory get_stats
# Add memory (1536 zeros for testing)
dfx canister call vector-db-memory add_memory "(principal \"$(dfx identity get-principal)\", vec { ... }, \"Test memory\", \"{}\")"

# Vector DB Skills Tests
dfx canister call vector-db-skills list_skills
dfx canister call vector-db-skills add_skill '("3d-printing", "3D Printing", "Knowledge about 3D printing techniques")'
```

### View Candid UI

```bash
# Get canister ID
KIP_ID=$(dfx canister id kip-wasm)

# Open in browser
echo "http://127.0.0.1:4943/?canisterId=$KIP_ID"
```

## Mainnet Deployment

### Prerequisites

1. Create cycles wallet
2. Ensure sufficient cycles (3T+ recommended)
3. Verify correct identity

### Deploy to Mainnet

```bash
# Using deployment script
./scripts/deploy-mainnet.sh

# Or manually
ADMIN=$(dfx identity get-principal)
dfx deploy --network ic kip-wasm --argument "(principal \"$ADMIN\")" --with-cycles 1000000000000
dfx deploy --network ic vector-db-memory --with-cycles 1000000000000
dfx deploy --network ic vector-db-skills --argument "(principal \"$ADMIN\")" --with-cycles 1000000000000
```

### Save Canister IDs

```bash
# After deployment, save these IDs
dfx canister --network ic id kip-wasm
dfx canister --network ic id vector-db-memory
dfx canister --network ic id vector-db-skills

# Add to .env file
echo "CANISTER_ID_KIP_WASM=<id>" >> .env
echo "CANISTER_ID_VECTOR_DB_MEMORY=<id>" >> .env
echo "CANISTER_ID_VECTOR_DB_SKILLS=<id>" >> .env
```

## Canister Management

### Check Canister Status

```bash
dfx canister status kip-wasm
dfx canister --network ic status kip-wasm
```

### Add Cycles

```bash
dfx canister deposit-cycles 1000000000000 kip-wasm
dfx canister --network ic deposit-cycles 1000000000000 kip-wasm
```

### Upgrade Canister

```bash
# After code changes
dfx build kip-wasm
dfx canister install kip-wasm --mode upgrade
```

### Stop/Start Canister

```bash
dfx canister stop kip-wasm
dfx canister start kip-wasm
```

## Integration with Existing Infrastructure

### Connect to Existing Canisters

```javascript
// In your frontend
const gospelActor = Actor.createActor(gospelIdlFactory, {
  agent,
  canisterId: "tkhlo-syaaa-aaaao-qk34a-cai", // Gospel
});

const kipWasmActor = Actor.createActor(kipWasmIdlFactory, {
  agent,
  canisterId: process.env.CANISTER_ID_KIP_WASM, // New KIP WASM
});
```

### Connect to Digital Ocean Bridge

```javascript
// Bridge endpoint
const BRIDGE_URL = "http://138.197.211.87:5000";

// Example chat request
const response = await fetch(`${BRIDGE_URL}/chat`, {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({
    principal: user.principal,
    message: "Hello Tia",
    gospel: gospel,
    scripture: scripture,
    memory: userMemory,
    skills: enabledSkills,
  }),
});
```

## Architecture Notes

### KIP Memory Flow

```
Session Start
    ↓
NEW KIP WASM (temp storage)
- Load recent context from EXISTING KIP (long-term)
- Store active session data
    ↓
Session End
- Compress session
- Store summaries in EXISTING KIP (long-term)
- Clear temp data
```

### Vector DB Flow

```
User Message
    ↓
Generate Embedding (Digital Ocean Bridge)
    ↓
Search Vector DB Memory (personal context)
Search Vector DB Skills (enabled skills only)
    ↓
Send to Claude API (with context)
    ↓
Store Response Embedding
```

## Performance

- **KIP WASM:** ~10ms query time, 2GB+ stable memory
- **Vector DB Memory:** 10-50ms search (1K embeddings)
- **Vector DB Skills:** 10-50ms search (1K embeddings)

## Security

- **Admin-only methods:** Requires admin Principal verification
- **User isolation:** Vector DB Memory filters by Principal
- **Lockout system:** Automatic timeouts on violations
- **Token validation:** Balance checks before operations

## Monitoring

```bash
# Check cycles regularly
dfx canister status kip-wasm --network ic

# Monitor storage
dfx canister call kip-wasm get_user_count
dfx canister call vector-db-memory get_stats
dfx canister call vector-db-skills get_stats
```

## Troubleshooting

**Build failures:**
```bash
# Clean build
cargo clean
dfx build --clean
```

**Candid errors:**
```bash
# Regenerate Candid
dfx build
```

**Deployment failures:**
```bash
# Check cycles
dfx wallet balance --network ic

# Check identity
dfx identity whoami
```

## Next Steps

1. ✅ Deploy canisters locally
2. ✅ Test all methods
3. Deploy to mainnet
4. Integrate with frontend
5. Connect to Digital Ocean Bridge
6. Load initial Gospel & Scripture
7. Add initial skills knowledge
8. Test end-to-end flow

---

**Ready to deploy! Let's ship TIA! 🚀**
