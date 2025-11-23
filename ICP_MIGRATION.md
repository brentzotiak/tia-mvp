# TIA - FULL ICP MIGRATION PLAN

**Goal:** 100% on-chain. Zero servers. Maximum speed.

---

## 🎯 NEW ARCHITECTURE

```
┌─────────────────────────────────────────────────────┐
│  FRONTEND (ICP Asset Canister)                      │
│  https://tia.zotiak.ai → ICP Asset Canister         │
│  - React build deployed to IC                       │
│  - No server, no nginx                              │
│  - Instant global CDN                               │
└─────────────────────────────────────────────────────┘
                    ↓ (Direct canister calls)
┌─────────────────────────────────────────────────────┐
│  TIA-BACKEND (Rust Canister)                        │
│  - HTTPS outcalls to Anthropic                      │
│  - HTTPS outcalls to OpenAI                         │
│  - Calls KIP canister for auth                      │
│  - Stripe webhooks                                  │
└─────────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────────┐
│  DATA CANISTERS (Already Built!)                    │
│  - KIP: Users, tokens, profiles                     │
│  - Gospel: System prompts                           │
│  - Vector DBs: Memory, skills                       │
└─────────────────────────────────────────────────────┘
```

---

## 🏗️ WHAT WE'RE BUILDING

### 1. `tia-backend` Canister (Rust)

**Endpoints:**
```rust
// Chat
#[update]
async fn chat(message: String, principal: Principal, history: Vec<Message>) -> Result<ChatResponse, String>
    → HTTPS outcall to Anthropic API
    → Load Gospel from gospel canister
    → Return AI response

// Auth (delegates to KIP)
#[update]
async fn signup(email: String, password: String, name: String) -> Result<User, String>
    → Call kip_canister.create_user()
    → Return JWT

#[query]
async fn login(email: String, password: String) -> Result<LoginResponse, String>
    → Verify credentials
    → Return JWT

// Embeddings
#[update]
async fn generate_embedding(text: String) -> Result<Vec<f32>, String>
    → HTTPS outcall to OpenAI
    → Return embedding vector

// Stripe
#[update]
async fn create_checkout(price_id: String, tokens: u64) -> Result<CheckoutSession, String>
    → HTTPS outcall to Stripe API
    → Return checkout URL

#[update]
async fn stripe_webhook(payload: Vec<u8>, signature: String) -> Result<(), String>
    → Verify Stripe signature
    → Process payment
    → Call kip_canister.add_tokens()
```

### 2. `tia-frontend` Asset Canister

**Configuration:**
```json
// dfx.json
{
  "canisters": {
    "tia-frontend": {
      "type": "assets",
      "source": ["frontend/dist"]
    }
  }
}
```

**Deployment:**
```bash
cd frontend
npm run build
dfx deploy tia-frontend --network ic
```

**Result:** https://[canister-id].icp0.io

---

## 📋 MIGRATION STEPS

### Phase 1: Backend Canister (2 hours)
- [x] Create `backend/tia-backend/` Rust canister
- [ ] Add HTTPS outcalls dependency
- [ ] Implement `/chat` endpoint
- [ ] Implement auth delegation to KIP
- [ ] Implement embeddings endpoint
- [ ] Test locally with `dfx start`

### Phase 2: Frontend Asset Canister (30 min)
- [ ] Update `dfx.json` with asset canister
- [ ] Build frontend for production
- [ ] Deploy to IC as asset canister
- [ ] Get canister URL

### Phase 3: Integration (1 hour)
- [ ] Update frontend to call Rust backend
- [ ] Test all endpoints
- [ ] Deploy to IC mainnet

### Phase 4: DNS & Domains (30 min)
- [ ] Get ICP canister URLs
- [ ] Update DNS:
  ```
  tia.zotiak.ai CNAME [frontend-canister-id].icp0.io
  ```
- [ ] Configure custom domain in ICP

### Phase 5: Kill the Droplet (5 min)
- [ ] Verify everything works on ICP
- [ ] Delete Digital Ocean droplet
- [ ] 🎉 100% decentralized!

---

## 💻 CODE STRUCTURE

```
tia-mvp/
├── dfx.json                    # ICP configuration
├── backend/
│   ├── kip-wasm/              # ✅ Already deployed
│   ├── vector-db-memory/      # ✅ Already deployed
│   ├── vector-db-skills/      # ✅ Already deployed
│   └── tia-backend/           # 🆕 NEW - Main API gateway
│       ├── Cargo.toml
│       ├── src/
│       │   └── lib.rs         # All endpoints here
│       └── tia-backend.did    # Candid interface
├── frontend/
│   ├── dist/                  # Build output → Asset canister
│   └── src/                   # React source
└── bridge/                    # 🗑️ DELETE after migration
```

---

## 🔧 IMPLEMENTATION DETAILS

### HTTPS Outcalls (Anthropic Example)

```rust
use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpMethod, HttpResponse, TransformArgs,
};

#[update]
async fn chat(message: String, principal: Principal) -> Result<String, String> {
    // 1. Load Gospel
    let gospel = call_gospel_canister().await?;

    // 2. Build Anthropic request
    let url = "https://api.anthropic.com/v1/messages";
    let body = json!({
        "model": "claude-sonnet-4-20250514",
        "max_tokens": 2048,
        "system": gospel,
        "messages": [{"role": "user", "content": message}]
    });

    // 3. Make HTTPS outcall
    let request = CanisterHttpRequestArgument {
        url: url.to_string(),
        method: HttpMethod::POST,
        body: Some(serde_json::to_vec(&body).unwrap()),
        max_response_bytes: Some(2_000_000),
        transform: None,
        headers: vec![
            HttpHeader {
                name: "Content-Type".to_string(),
                value: "application/json".to_string(),
            },
            HttpHeader {
                name: "x-api-key".to_string(),
                value: env::var("ANTHROPIC_API_KEY").unwrap(),
            },
            HttpHeader {
                name: "anthropic-version".to_string(),
                value: "2023-06-01".to_string(),
            },
        ],
    };

    let response = http_request(request).await
        .map_err(|e| format!("HTTP request failed: {:?}", e))?;

    // 4. Parse response
    let ai_response: AnthropicResponse = serde_json::from_slice(&response.body)
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    Ok(ai_response.content[0].text.clone())
}
```

### Environment Variables on ICP

**Option 1: Hardcode in canister (for MVP)**
```rust
const ANTHROPIC_API_KEY: &str = "sk-ant-...";
```

**Option 2: Admin-only update function**
```rust
thread_local! {
    static API_KEYS: RefCell<ApiKeys> = RefCell::new(ApiKeys::default());
}

#[update]
fn set_api_keys(anthropic: String, openai: String) -> Result<(), String> {
    let caller = ic_cdk::caller();
    if !is_admin(caller) {
        return Err("Unauthorized".to_string());
    }
    API_KEYS.with(|keys| {
        *keys.borrow_mut() = ApiKeys { anthropic, openai };
    });
    Ok(())
}
```

---

## 🚀 DEPLOYMENT COMMANDS

### Build & Deploy Everything
```bash
# 1. Build frontend
cd frontend
npm run build

# 2. Deploy all canisters to IC
cd ..
dfx deploy --network ic

# That's it! ✅
```

### Update Just Backend
```bash
dfx deploy tia-backend --network ic
```

### Update Just Frontend
```bash
cd frontend
npm run build
cd ..
dfx deploy tia-frontend --network ic
```

---

## 💰 COST COMPARISON

### Digital Ocean Droplet
- **Cost:** $12-24/month
- **Maintenance:** Hours per month
- **Scaling:** Manual
- **Downtime:** Possible
- **Speed:** Limited by server location

### ICP Canisters
- **Cost:** ~$5/month in cycles (we have 29TC!)
- **Maintenance:** Zero
- **Scaling:** Automatic
- **Downtime:** Never (blockchain SLA)
- **Speed:** Global CDN edge nodes

**Savings:** $7-19/month + HOURS of time

---

## ⚡ COMPETITIVE ADVANTAGES

### Ship Features in Minutes
```bash
# Old way (Droplet):
1. SSH to server
2. Pull code
3. Restart services
4. Debug nginx
5. Check logs
Total: 15-30 minutes

# New way (ICP):
1. dfx deploy --network ic
Total: 2 minutes
```

### Zero Downtime Deployments
- ICP upgrades canisters atomically
- No service interruption
- No nginx reload
- No process restart

### Global Scale Automatically
- Asset canister = Global CDN
- Smart routing to nearest node
- Handles millions of requests
- Zero config

### Truly Decentralized
- No single point of failure
- Censorship resistant
- User owns their data (on KIP)
- Open Internet Computer

---

## 🎯 SUCCESS METRICS

**Before (Droplet):**
- Deploy time: 15-30 min
- Manual SSH required
- Single server location
- Possible downtime
- Maintenance overhead

**After (ICP):**
- Deploy time: 2 min ✅
- Command line only ✅
- Global edge network ✅
- Zero downtime ✅
- Zero maintenance ✅

---

## 📞 NEXT IMMEDIATE ACTIONS

1. **Create tia-backend canister structure**
2. **Implement chat endpoint with HTTPS outcalls**
3. **Test locally**
4. **Deploy to IC**
5. **Update frontend to call ICP backend**
6. **Deploy frontend as asset canister**
7. **Point DNS to ICP**
8. **Delete droplet**

**LET'S BUILD THIS NOW!** 🚀

---

**This is how we win. Ship faster. Scale infinitely. Zero ops.**
