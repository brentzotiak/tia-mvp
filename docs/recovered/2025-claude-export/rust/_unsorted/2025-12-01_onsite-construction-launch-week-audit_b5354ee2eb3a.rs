═══════════════════════════════════════════════════════════════════
COMPLETE SYSTEM - NO FLASK, NO DATABASE, ALL ON-CHAIN
═══════════════════════════════════════════════════════════════════

┌─────────────────────────────────────────────────────────────────┐
│ REACT FRONTEND (Vercel)                                         │
│                                                                 │
│ Pages:                                                          │
│ ├─ / - Landing page                                            │
│ ├─ /signup - Internet Identity auth                            │
│ ├─ /dashboard - Business stats & conversations                 │
│ ├─ /settings - Widget customization                            │
│ └─ /admin - Zotiak admin (if caller == ADMIN_PRINCIPAL)        │
│                                                                 │
│ Auth: Internet Identity (no backend needed!)                   │
│ API Calls: Candid RPC calls directly to KIP-KBOT               │
└─────────────────────────────────────────────────────────────────┘
         │ Candid direct RPC
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ CLOUDFLARE WORKER ($0)                                          │
│                                                                 │
│ Purpose: Stripe webhook relay ONLY                             │
│                                                                 │
│ Code (~50 lines):                                               │
│ addEventListener('fetch', event => {                            │
│   const sig = event.request.headers.get('stripe-signature');   │
│   // Verify Stripe signature                                   │
│   const event_obj = webhook.constructEvent(body, sig, secret); │
│   // Call KIP-KBOT.update_subscription()                       │
│   // Return 200 OK                                             │
│ })                                                              │
│                                                                 │
│ No auth needed - relay only                                    │
│ Cloudflare free tier: 100K requests/day                        │
└─────────────────────────────────────────────────────────────────┘
         │ Candid RPC
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ ICP CANISTER 1: WIDGET (2 MB WASM)                              │
│                                                                 │
│ Single file: lib.rs                                             │
│                                                                 │
│ #[query]                                                        │
│ pub fn http_request(req: HttpRequest) -> HttpResponse {        │
│     match req.url.as_str() {                                   │
│         "/chat.js" => serve_file(CHAT_JS),                     │
│         _ => 404_response(),                                   │
│     }                                                           │
│ }                                                               │
│                                                                 │
│ Embedded on customer websites:                                 │
│ <script src="https://[WIDGET_CANISTER].icp0.io/chat.js"        │
│         data-key="widget_abc123"></script>                      │
│                                                                 │
│ That's it. Serves 1 file.                                      │
└─────────────────────────────────────────────────────────────────┘
         │ Candid RPC
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ ICP CANISTER 2: KIP-KBOT (4-5 MB WASM)                          │
│                                                                 │
│ EVERYTHING ELSE LIVES HERE                                     │
│                                                                 │
│ Storage:                                                        │
│ StableBTreeMap<Principal, BusinessData>                        │
│                                                                 │
│ Modules (17):                                                   │
│ ├─ manager.rs                 (business data, session)         │
│ ├─ orchestrator.rs            (routing decisions)              │
│ ├─ intelligence.rs            (context + search)               │
│ ├─ customer_service_os.rs     (pattern matching)               │
│ ├─ scraper.rs                 (Jina AI calls)                  │
│ ├─ escalation.rs              (SendGrid emails)                │
│ ├─ http.rs                    (Anthropic, Jina, SendGrid)      │
│ ├─ conversations.rs           (message storage)                │
│ ├─ cache.rs                   (response caching)               │
│ ├─ analytics.rs               (usage tracking)                 │
│ ├─ pii_handler.rs             (PII masking)                    │
│ ├─ audit_log.rs               (access tracking)                │
│ ├─ safety.rs                  (input validation)               │
│ ├─ widget.rs                  (widget config)                  │
│ ├─ onboarding.rs              (business creation)              │
│ ├─ rate_limit.rs              (abuse prevention)               │
│ └─ heap_manager.rs            (cleanup & heartbeat)            │
│                                                                 │
│ Public Functions:                                               │
│ ├─ create_business(name, email, website) → widget_key          │
│ ├─ process_message(widget_key, message) → response             │
│ ├─ get_widget_config(widget_key) → config                      │
│ ├─ update_widget_config(config) → ()                           │
│ ├─ trigger_scrape() → status                                   │
│ ├─ get_conversations() → vec<Conversation>                     │
│ ├─ get_analytics() → BusinessMetrics                           │
│ ├─ update_subscription(customer_id, tier) → ()                 │
│ └─ get_system_health() → SystemHealth (admin only)             │
│                                                                 │
│ All data persists in stable memory                             │
│ All auth via Internet Identity Principal                       │
└─────────────────────────────────────────────────────────────────┘
         │ HTTPS outcalls (ICP Management Canister)
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ EXTERNAL APIS (Cost: ~$0.10/business/month)                    │
│                                                                 │
│ ├─ Anthropic Haiku ($0.05/month per business)                  │
│ │  └─ Fallback for complex questions                           │
│ │                                                               │
│ ├─ Jina AI ($0.01/month per business)                          │
│ │  └─ Website scraping                                         │
│ │                                                               │
│ ├─ SendGrid ($0.03/month per business)                         │
│ │  └─ Escalation emails                                        │
│ │                                                               │
│ └─ Stripe (Payment processing)                                 │
│    └─ Webhook via Cloudflare Worker                            │
└─────────────────────────────────────────────────────────────────┘
