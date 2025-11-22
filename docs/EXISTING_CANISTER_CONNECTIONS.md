# EXISTING CANISTER CONNECTIONS GUIDE

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

This document provides connection details and integration patterns for existing deployed ICP canisters that TIA MVP will use.

**CRITICAL:** Do NOT modify these canisters. Only READ from them and integrate with their existing interfaces.

---

## GOSPEL CANISTER

### Basic Info
- **Canister ID:** `tkhlo-syaaa-aaaao-qk34a-cai`
- **Status:** IMMUTABLE - Never modify
- **Network:** IC Mainnet
- **Purpose:** Core Tia personality and behavior

### What It Contains
- Base personality traits
- Ethical guidelines
- Safety boundaries
- Communication style
- Core values

### How To Connect

**JavaScript/React Frontend:**
```javascript
import { Actor, HttpAgent } from "@dfinity/agent";
import { idlFactory } from "./gospel.did.js";

const GOSPEL_CANISTER_ID = "tkhlo-syaaa-aaaao-qk34a-cai";

// Create agent
const agent = new HttpAgent({
  host: "https://ic0.app"
});

// Create actor
const gospelActor = Actor.createActor(idlFactory, {
  agent,
  canisterId: GOSPEL_CANISTER_ID,
});

// Fetch gospel text
const gospel = await gospelActor.get_gospel();
console.log(gospel);
```

**Expected Methods:**
```candid
service : {
  get_gospel: () -> (text) query;
  get_version: () -> (nat32) query;
}
```

### Integration Points

**System Prompt Building:**
```javascript
// Digital Ocean bridge builds prompt
async function buildSystemPrompt(principal) {
  const gospel = await fetchGospel(); // From Gospel canister
  const scripture = await fetchScripture(); // From Scripture canister
  const userContext = await fetchUserContext(principal); // From KIP WASM
  const skills = await fetchEnabledSkills(principal); // From Skills Vector DB

  return `${gospel}\n\n${scripture}\n\n${userContext}\n\n${skills}`;
}
```

**Caching:**
- Gospel never changes (immutable)
- Cache for 24 hours or indefinitely
- Reduces canister calls
- Faster prompt building

---

## SCRIPTURE CANISTER

### Basic Info
- **Canister ID:** (Need to get from deployment)
- **Status:** Existing - Do not rebuild
- **Network:** IC Mainnet
- **Purpose:** Updateable behavior extensions

### What It Contains
- Feature updates
- Behavior refinements
- New capabilities
- Bug fixes
- Seasonal/contextual adjustments

### How To Connect

**JavaScript/React Frontend:**
```javascript
const SCRIPTURE_CANISTER_ID = "scripture-canister-id"; // Replace with actual

const scriptureActor = Actor.createActor(scriptureIdlFactory, {
  agent,
  canisterId: SCRIPTURE_CANISTER_ID,
});

// Fetch scripture text
const scripture = await scriptureActor.get_scripture();
```

**Expected Methods:**
```candid
service : {
  get_scripture: () -> (text) query;
  update_scripture: (text) -> () onlyAdmin;
  get_version: () -> (nat32) query;
}
```

### Integration Points

**System Prompt:**
- Fetched after Gospel
- Appended to prompt
- Can be cached for 1 hour (updates infrequent)

**Admin Updates:**
- Only authorized Principal can update
- Frontend doesn't need update capability
- Backend bridge calls this

---

## MANAGER CANISTER

### Basic Info
- **Canister ID:** `ezilw-jqaaa-aaaad-acvyq-cai`
- **Status:** Existing - Core routing system
- **Network:** IC Mainnet
- **Purpose:** Request routing, load balancing, moderation

### What It Does
- Routes users to available WORK canisters
- Routes data requests to correct KIP bucket
- Enforces lockout/moderation checks
- Load balances across canisters
- Spawns new canisters when needed
- Coordinates cross-canister calls

### How To Connect

**JavaScript/React Frontend:**
```javascript
const MANAGER_CANISTER_ID = "ezilw-jqaaa-aaaad-acvyq-cai";

const managerActor = Actor.createActor(managerIdlFactory, {
  agent,
  canisterId: MANAGER_CANISTER_ID,
});

// Route chat request
const response = await managerActor.route_chat_request({
  principal: userPrincipal,
  message: "Hello Tia",
  settings: {
    voice_enabled: true,
    video_enabled: false,
  }
});
```

**Expected Methods:**
```candid
type ChatRequest = record {
  principal: principal;
  message: text;
  settings: UserSettings;
};

type ChatResponse = record {
  text: text;
  voice_url: opt text;
  video_url: opt text;
  tokens_used: nat64;
  new_balance: nat64;
};

service : {
  route_chat_request: (ChatRequest) -> (ChatResponse);
  check_user_status: (principal) -> (UserStatus) query;
  get_token_balance: (principal) -> (nat64) query;
  register_canister: (text, principal) -> () onlyAdmin;
}
```

### Integration Pattern

**Frontend → Manager Flow:**
```javascript
async function sendMessage(message, userPrincipal) {
  // 1. Check user status first (lockout, balance)
  const status = await managerActor.check_user_status(userPrincipal);

  if (status.locked_out) {
    return { error: "Account temporarily locked" };
  }

  if (status.token_balance < 1) {
    return { error: "Insufficient tokens" };
  }

  // 2. Send chat request
  const response = await managerActor.route_chat_request({
    principal: userPrincipal,
    message: message,
    settings: getUserSettings(), // From frontend state
  });

  // 3. Update UI with response
  return response;
}
```

### Manager Routes To:
1. **Gospel Canister** - Personality
2. **Scripture Canister** - Updates
3. **KIP WASM Canister** - User data (NEW - we build this)
4. **Vector DB Canisters** - Memory + Skills (NEW - we build this)
5. **Digital Ocean Bridge** - External APIs

---

## EXISTING KIP MEMORY CANISTER

### Basic Info
- **Canister ID:** `yho7h-cyaaa-aaaak-qurfa-cai`
- **Status:** Existing - May need updates for integration
- **Network:** IC Mainnet
- **Purpose:** Original memory storage

### Current Status
- May be from previous TIA implementation
- Need to verify data structure
- Might need migration to new KIP WASM canister
- Or integrate with new Vector DB canisters

### Investigation Needed

**Questions to answer:**
1. What data is currently stored?
2. What's the data schema?
3. Can we migrate to new KIP WASM?
4. Or should we keep as legacy and use new canisters?

**How to investigate:**
```javascript
const KIP_MEMORY_ID = "yho7h-cyaaa-aaaak-qurfa-cai";

// Try to call methods
const kipActor = Actor.createActor(kipIdlFactory, {
  agent,
  canisterId: KIP_MEMORY_ID,
});

// See what methods exist
console.log(await kipActor.__get_candid_interface_tmp_hack());
```

### Integration Strategy

**Option A: Migrate Data**
- Export all data from existing canister
- Import into new KIP WASM canister
- Deprecate old canister

**Option B: Dual Use**
- Keep existing for legacy data
- New KIP WASM for new users
- Gradually migrate users

**Decision:** TBD based on investigation

---

## DIGITAL OCEAN BRIDGE

### Basic Info
- **Server:** 138.197.211.87:5000
- **Status:** Already deployed
- **Purpose:** External API integrations

### Endpoints

**AI Services:**
```
POST /chat
POST /transcribe (Whisper STT)
POST /tts/standard (Edge TTS)
POST /tts/premium (ElevenLabs)
POST /vision (Claude Vision)
POST /generate-video (ElevenLabs Video)
```

**Image Services:**
```
POST /generate-image (DALL-E 3)
POST /edit-image/remove-bg
POST /edit-image/inpaint
POST /edit-image/upscale
POST /vectorize (Potrace)
POST /frame-split
```

**Email Services:**
```
POST /gmail/draft
POST /gmail/read
POST /dmail/send
```

**OAuth Services:**
```
GET /oauth/gmail
GET /oauth/gdrive
GET /oauth/gcalendar
GET /oauth/dropbox
GET /oauth/outlook
```

**Embedding Services:**
```
POST /embed (OpenAI embeddings)
```

### How To Connect

**From Frontend (via Manager):**
```javascript
// Frontend doesn't call bridge directly
// Goes through Manager canister

// Manager calls bridge like this (backend):
async function callBridge(endpoint, data, encryption_key) {
  // Encrypt request
  const encrypted = encrypt(data, encryption_key);

  // Call bridge
  const response = await fetch(`http://138.197.211.87:5000${endpoint}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ encrypted_payload: encrypted })
  });

  // Decrypt response
  const result = await response.json();
  return decrypt(result.encrypted_response, encryption_key);
}
```

### Security

**Encryption:**
- All requests encrypted with master.key
- API keys stored securely in bridge (env vars)
- Rate limiting per user
- Request signing from ICP canisters

**Authentication:**
- Manager canister signs requests
- Bridge verifies signature
- Prevents unauthorized access

---

## INTEGRATION CHECKLIST

### Before Building Frontend

- [ ] Get Scripture canister ID
- [ ] Verify Gospel canister accessible
- [ ] Verify Manager canister accessible
- [ ] Investigate existing KIP Memory canister
- [ ] Test Digital Ocean bridge endpoints
- [ ] Get encryption key for bridge communication
- [ ] Verify Internet Identity integration

### Connection Testing

**Test Gospel:**
```bash
dfx canister --network ic call tkhlo-syaaa-aaaao-qk34a-cai get_gospel
```

**Test Manager:**
```bash
dfx canister --network ic call ezilw-jqaaa-aaaad-acvyq-cai get_token_balance '(principal "...")'
```

**Test Bridge:**
```bash
curl -X POST http://138.197.211.87:5000/chat \
  -H "Content-Type: application/json" \
  -d '{"message": "test"}'
```

---

## ERROR HANDLING

### Canister Unreachable
```javascript
try {
  const gospel = await gospelActor.get_gospel();
} catch (error) {
  console.error("Gospel canister unreachable:", error);
  // Fall back to cached version
  const cachedGospel = localStorage.getItem('gospel_cache');
  if (cachedGospel) return cachedGospel;
  throw new Error("Cannot load Tia personality");
}
```

### Manager Routing Failure
```javascript
try {
  const response = await managerActor.route_chat_request(request);
} catch (error) {
  // Check if it's a lockout
  if (error.message.includes("locked")) {
    return { error: "Account temporarily restricted" };
  }

  // Check if it's insufficient balance
  if (error.message.includes("balance")) {
    return { error: "Please add more tokens" };
  }

  // Unknown error
  return { error: "Service temporarily unavailable" };
}
```

### Bridge Timeout
```javascript
const BRIDGE_TIMEOUT = 30000; // 30 seconds

async function callBridgeWithTimeout(endpoint, data) {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), BRIDGE_TIMEOUT);

  try {
    const response = await fetch(bridgeUrl + endpoint, {
      signal: controller.signal,
      // ... request options
    });
    clearTimeout(timeout);
    return response;
  } catch (error) {
    if (error.name === 'AbortError') {
      throw new Error('Request timeout - please try again');
    }
    throw error;
  }
}
```

---

## DEVELOPMENT ENVIRONMENT

### Local Testing

**Run local replica:**
```bash
dfx start --background --clean
```

**Deploy test canisters:**
```bash
# Can't deploy Gospel/Manager (on mainnet)
# Test with local versions for development

dfx deploy test-gospel
dfx deploy test-manager
```

**Point frontend to local:**
```javascript
const isLocal = process.env.NODE_ENV === 'development';

const agent = new HttpAgent({
  host: isLocal ? "http://localhost:8000" : "https://ic0.app"
});

if (isLocal) {
  agent.fetchRootKey(); // Only in development
}
```

---

## PRODUCTION DEPLOYMENT

### Frontend Connects To:
- Gospel: `tkhlo-syaaa-aaaao-qk34a-cai` (IC mainnet)
- Scripture: `<scripture-id>` (IC mainnet)
- Manager: `ezilw-jqaaa-aaaad-acvyq-cai` (IC mainnet)
- KIP WASM: `<new-canister-id>` (IC mainnet - we deploy)
- Vector DBs: `<new-canister-ids>` (IC mainnet - we deploy)

### Manager Connects To:
- Digital Ocean Bridge: `138.197.211.87:5000`
- All ICP canisters (existing + new)

---

## NEXT STEPS

1. Verify all canister IDs
2. Get Candid interface files (.did)
3. Test connection to each canister
4. Investigate existing KIP Memory
5. Set up development environment
6. Create connection utilities for frontend
7. Test end-to-end flow

---

*Once connections verified, we can build with confidence*
