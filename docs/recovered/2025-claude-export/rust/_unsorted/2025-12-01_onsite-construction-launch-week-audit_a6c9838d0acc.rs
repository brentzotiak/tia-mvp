═══════════════════════════════════════════════════════════════════
SIMPLIFIED ARCHITECTURE - PRODUCTION READY
═══════════════════════════════════════════════════════════════════

┌─────────────────────────────────────────────────────────────────┐
│ REACT FRONTEND (Vercel OR ICP Asset Canister)                  │
│                                                                 │
│ Routes:                                                         │
│ ├─ / - Landing page                                            │
│ ├─ /signup - Internet Identity login                           │
│ ├─ /dashboard - Business owner view                            │
│ └─ /admin - Zotiak admin view (if caller == ADMIN_PRINCIPAL)   │
│                                                                 │
│ Auth:                                                           │
│ └─ Internet Identity (no session tokens needed!)               │
└─────────────────────────────────────────────────────────────────┘
         │
         │ Candid calls (direct - no middleware!)
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ CLOUDFLARE WORKER (Stripe webhook relay only)                  │
│                                                                 │
│ addEventListener('fetch', event => {                            │
│   // Verify Stripe signature                                   │
│   // Parse webhook event                                       │
│   // Call KIP_KBOT.update_subscription()                       │
│   // Return 200 to Stripe                                      │
│ })                                                              │
│                                                                 │
│ Cost: FREE (Workers free tier)                                 │
│ Code: ~50 lines JavaScript                                     │
└─────────────────────────────────────────────────────────────────┘
         │
         │ Candid calls
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ ICP CANISTER 1: WIDGET (Rust WASM - 2 MB)                      │
│                                                                 │
│ Single purpose: Serve chat.js file                             │
│                                                                 │
│ lib.rs:                                                         │
│ #[query]                                                        │
│ fn http_request(req: HttpRequest) -> HttpResponse {            │
│     serve_file("chat.js")                                      │
│ }                                                               │
│                                                                 │
│ Embedded on customer websites:                                 │
│ <script src="https://[widget-canister].icp0.io/chat.js"        │
│         data-key="widget_abc123"></script>                      │
└─────────────────────────────────────────────────────────────────┘
         │
         │ Candid calls
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ ICP CANISTER 2: KIP-KBOT (Rust WASM - 4-5 MB)                  │
│                                                                 │
│ EVERYTHING LIVES HERE:                                         │
│                                                                 │
│ 17 MODULES:                                                     │
│                                                                 │
│ ┌─────────────────────────────────────────────────────────────┐│
│ │ CORE (10 modules)                                           ││
│ ├─────────────────────────────────────────────────────────────┤│
│ │ 1. manager.rs                                               ││
│ │    ├─ Business data storage (StableBTreeMap)               ││
│ │    ├─ Session handling (uses II Principal directly)        ││
│ │    └─ Widget key → Principal mapping                       ││
│ │                                                             ││
│ │ 2. orchestrator.rs                                          ││
│ │    └─ Route decisions (CS OS → cache → scrape → AI)        ││
│ │                                                             ││
│ │ 3. intelligence.rs                                          ││
│ │    └─ Context building from scraped content                ││
│ │                                                             ││
│ │ 4. customer_service_os.rs                                   ││
│ │    ├─ Pattern matching (FREE!)                             ││
│ │    ├─ Escalation triggers                                  ││
│ │    └─ Personality & tone                                   ││
│ │                                                             ││
│ │ 5. scraper.rs                                               ││
│ │    └─ Website scraping (Jina AI)                           ││
│ │                                                             ││
│ │ 6. escalation.rs                                            ││
│ │    └─ Email escalations (SendGrid)                         ││
│ │                                                             ││
│ │ 7. http.rs                                                  ││
│ │    ├─ Anthropic Haiku/Sonnet                               ││
│ │    ├─ Jina AI                                              ││
│ │    └─ SendGrid                                             ││
│ │                                                             ││
│ │ 8. conversations.rs                                         ││
│ │    └─ Message storage (StableBTreeMap)                     ││
│ │                                                             ││
│ │ 9. cache.rs                                                 ││
│ │    └─ Response caching (HashMap in heap)                   ││
│ │                                                             ││
│ │ 10. analytics.rs                                            ││
│ │     ├─ Usage tracking (per business)                       ││
│ │     └─ Stored in BusinessData.analytics_cache              ││
│ └─────────────────────────────────────────────────────────────┘│
│                                                                 │
│ ┌─────────────────────────────────────────────────────────────┐│
│ │ SECURITY (3 modules)                                        ││
│ ├─────────────────────────────────────────────────────────────┤│
│ │ 11. pii_handler.rs - Mask PII                               ││
│ │ 12. audit_log.rs - Track access                             ││
│ │ 13. safety.rs - Content validation                          ││
│ └─────────────────────────────────────────────────────────────┘│
│                                                                 │
│ ┌─────────────────────────────────────────────────────────────┐│
│ │ BUSINESS OPS (2 modules)                                    ││
│ ├─────────────────────────────────────────────────────────────┤│
│ │ 14. widget.rs - Widget config storage                       ││
│ │ 15. onboarding.rs - Business creation                       ││
│ └─────────────────────────────────────────────────────────────┘│
│                                                                 │
│ ┌─────────────────────────────────────────────────────────────┐│
│ │ OPERATIONS (2 modules)                                      ││
│ ├─────────────────────────────────────────────────────────────┤│
│ │ 16. rate_limit.rs - Per-business limits                     ││
│ │ 17. heap_manager.rs - Cleanup (heartbeat)                   ││
│ └─────────────────────────────────────────────────────────────┘│
│                                                                 │
│ STORAGE (StableBTreeMap<Principal, BusinessData>):             │
│                                                                 │
│ BusinessData = {                                                │
│   principal: Principal,                                         │
│   business_name: String,                                        │
│   email: String,                                                │
│   website_url: String,                                          │
│   stripe_customer_id: Option<String>,                           │
│   subscription_tier: u8,                                        │
│   subscription_status: String,                                  │
│   widget_key: String,                                           │
│   widget_config: WidgetConfig,                                  │
│   scraped_website: WebsiteData,                                 │
│   conversations: HashMap<String, Conversation>,                 │
│   analytics_cache: AnalyticsCache,                              │
│   created_at: u64,                                              │
│ }                                                               │
│                                                                 │
│ ADMIN PRINCIPAL (Hardcoded):                                   │
│ const ADMIN_PRINCIPAL: &str = "your-ii-principal-here";        │
│                                                                 │
│ fn is_admin() -> bool {                                         │
│     ic_cdk::api::caller().to_text() == ADMIN_PRINCIPAL          │
│ }                                                               │
└─────────────────────────────────────────────────────────────────┘
         │
         │ HTTPS outcalls (via ICP Management Canister)
         ↓
┌─────────────────────────────────────────────────────────────────┐
│ EXTERNAL APIS                                                   │
│ ├─ Anthropic (Haiku/Sonnet)                                    │
│ ├─ Jina AI (scraping)                                          │
│ ├─ SendGrid (emails)                                           │
│ └─ Stripe (via Cloudflare Worker)                              │
└─────────────────────────────────────────────────────────────────┘
