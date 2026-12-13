┌─────────────────────────────────────────────────────────────────┐
│ REACT FRONTEND (Vercel - FREE)                                 │
│                                                                 │
│ Simple pages:                                                   │
│ ├─ /signup - Email, password, website URL                      │
│ ├─ /dashboard - Usage stats, conversations                     │
│ └─ /settings - Widget code, branding                           │
│                                                                 │
│ NO blockchain wallet! Regular signup!                          │
└─────────────────────────────────────────────────────────────────┘
         ↓ HTTP REST
┌─────────────────────────────────────────────────────────────────┐
│ FLASK BACKEND (DO Droplet - $24/month)                         │
│                                                                 │
│ Endpoints:                                                      │
│ ├─ POST /api/signup                                            │
│ │   └─ Create business, call KIP-KBOT to scrape               │
│ ├─ POST /api/login                                             │
│ │   └─ JWT auth                                                │
│ ├─ POST /stripe/webhook                                        │
│ │   └─ Handle subscription events                              │
│ └─ GET /api/conversations                                      │
│     └─ Proxy to KIP-KBOT (view only)                           │
│                                                                 │
│ PostgreSQL (lightweight):                                      │
│ ├─ businesses (id, email, password_hash, stripe_id)            │
│ └─ principals (business_id → ICP Principal)                    │
│                                                                 │
│ NO DB PROXY! (Tier 2 feature)                                  │
└─────────────────────────────────────────────────────────────────┘
         ↓ Candid calls
┌─────────────────────────────────────────────────────────────────┐
│ ICP CANISTER 1: WIDGET (WASM - 2 MB)                           │
│                                                                 │
│ ONE FILE: lib.rs                                                │
│                                                                 │
│ #[query]                                                        │
│ fn http_request(req: HttpRequest) -> HttpResponse {            │
│     // Serve chat.js file                                      │
│     // Embeds on business website                              │
│ }                                                               │
│                                                                 │
│ Business embeds: <script src="widget-canister/chat.js">        │
│ chat.js calls: kipKbotActor.get_widget_config(widget_key)      │
└─────────────────────────────────────────────────────────────────┘
         ↓ Candid calls
┌─────────────────────────────────────────────────────────────────┐
│ ICP CANISTER 2: KIP-KBOT (WASM - 3-4 MB)                       │
│                                                                 │
│ 17 MODULES:                                                     │
│                                                                 │
│ ┌─────────────────────────────────────────┐                    │
│ │ CORE LOGIC (10 modules)                 │                    │
│ └─────────────────────────────────────────┘                    │
│                                                                 │
│ 1. manager.rs                                                   │
│    ├─ Session handling                                         │
│    ├─ Load BusinessData from StableBTreeMap                    │
│    └─ Create new businesses                                    │
│                                                                 │
│ 2. orchestrator.rs                                              │
│    ├─ Route decision (CS OS vs Cache vs Haiku)                 │
│    ├─ Check escalation triggers                                │
│    └─ Cost optimization                                        │
│                                                                 │
│ 3. intelligence.rs                                              │
│    ├─ Search scraped website content                           │
│    ├─ Build context for Haiku                                  │
│    └─ Extract relevant sections                                │
│                                                                 │
│ 4. customer_service_os.rs                                       │
│    ├─ CS OS EMBEDDED IN WASM (not loaded from ADMIN)           │
│    ├─ Pattern matching (hours, contact, FAQ)                   │
│    ├─ Escalation triggers                                      │
│    └─ Personality traits                                       │
│                                                                 │
│ 5. scraper.rs                                                   │
│    ├─ scrape_website() - Called on signup                      │
│    ├─ HTTP outcall to Jina AI                                  │
│    ├─ Extract text, build index                                │
│    └─ Store in BusinessData.website                            │
│                                                                 │
│ 6. escalation.rs                                                │
│    ├─ should_escalate() - Detection                            │
│    ├─ execute_escalation() - Send email                        │
│    └─ HTTP outcall to email service                            │
│                                                                 │
│ 7. http.rs                                                      │
│    ├─ call_anthropic() - Haiku fallback                        │
│    ├─ scrape_url() - Jina AI                                   │
│    ├─ send_email() - Escalations                               │
│    └─ Management canister consensus                            │
│                                                                 │
│ 8. conversations.rs                                             │
│    ├─ save_message() - To stable memory                        │
│    ├─ get_conversation() - Load history                        │
│    └─ Simple storage (no hot/warm/cold yet)                    │
│                                                                 │
│ 9. cache.rs                                                     │
│    ├─ get() - Check cache first                                │
│    ├─ set() - Cache Haiku responses                            │
│    ├─ HashMap in heap                                          │
│    └─ TTL: 1 hour                                              │
│                                                                 │
│ 10. analytics.rs                                                │
│     ├─ track_query() - Usage stats                             │
│     ├─ Store in BusinessData.analytics_cache                   │
│     └─ Simple counters (no ADMIN-DB sync yet)                  │
│                                                                 │
│ ┌─────────────────────────────────────────┐                    │
│ │ SECURITY (3 modules)                    │                    │
│ └─────────────────────────────────────────┘                    │
│                                                                 │
│ 11. pii_handler.rs                                              │
│     ├─ mask_email() - b***@email.com                           │
│     ├─ redact_patterns() - SSN, credit cards                   │
│     └─ Used in audit_log                                       │
│                                                                 │
│ 12. audit_log.rs                                                │
│     ├─ log_access() - Who accessed what                        │
│     ├─ Stored in stable memory                                 │
│     └─ Queryable by business                                   │
│                                                                 │
│ 13. safety.rs                                                   │
│     ├─ validate_input() - Basic checks                         │
│     ├─ validate_output() - No made-up data                     │
│     └─ Pattern matching (abuse, spam)                          │
│                                                                 │
│ ┌─────────────────────────────────────────┐                    │
│ │ OPERATIONS (2 modules)                  │                    │
│ └─────────────────────────────────────────┘                    │
│                                                                 │
│ 14. rate_limit.rs                                               │
│     ├─ Per-business limits (100 msg/hour)                      │
│     ├─ Soft warning, hard block                                │
│     └─ Simple counter in heap                                  │
│                                                                 │
│ 15. heap_manager.rs                                             │
│     ├─ Heartbeat cleanup (every 4 hours)                       │
│     ├─ Clear expired cache                                     │
│     └─ Session expiry                                          │
│                                                                 │
│ ┌─────────────────────────────────────────┐                    │
│ │ BUSINESS OPS (2 modules)                │                    │
│ └─────────────────────────────────────────┘                    │
│                                                                 │
│ 16. widget.rs                                                   │
│     ├─ get_widget_config() - Load branding                     │
│     ├─ Stored in BusinessData.widget_config                    │
│     └─ Colors, greeting, position                              │
│                                                                 │
│ 17. onboarding.rs                                               │
│     ├─ create_business() - Called from Flask                   │
│     ├─ Trigger website scrape                                  │
│     └─ Generate widget_key                                     │
│                                                                 │
│ ┌─────────────────────────────────────────┐                    │
│ │ STORAGE                                 │                    │
│ └─────────────────────────────────────────┘                    │
│                                                                 │
│ StableBTreeMap<Principal, BusinessData>                        │
│                                                                 │
│ type BusinessData = {                                           │
│     business_id: Principal,                                     │
│     business_name: String,                                      │
│     website_url: String,                                        │
│                                                                 │
│     // Scraped content                                          │
│     website: WebsiteData {                                      │
│         pages: Vec<ScrapedPage>,                                │
│         content_index: HashMap<String, Vec<usize>>,             │
│     },                                                          │
│                                                                 │
│     // Conversations                                            │
│     conversations: HashMap<String, Conversation>,               │
│                                                                 │
│     // Widget config                                            │
│     widget_config: WidgetConfig {                               │
│         widget_key: String,                                     │
│         colors: Colors,                                         │
│         greeting: String,                                       │
│     },                                                          │
│                                                                 │
│     // Analytics (simple)                                       │
│     analytics_cache: AnalyticsCache {                           │
│         messages_total: u64,                                    │
│         messages_this_month: u64,                               │
│         cache_hits: u64,                                        │
│         haiku_calls: u64,                                       │
│         escalations: u64,                                       │
│     },                                                          │
│                                                                 │
│     // CS OS embedded                                           │
│     cs_os_version: u32,  // Just track version                 │
│ }                                                               │
└─────────────────────────────────────────────────────────────────┘

EXTERNAL (via HTTPS outcalls):
├─ Anthropic Haiku API (fallback only)
├─ Jina AI (website scraping)
└─ Email service (escalations)
