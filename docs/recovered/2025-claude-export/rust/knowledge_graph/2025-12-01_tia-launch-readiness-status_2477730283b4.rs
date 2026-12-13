kip/src/

├── lib.rs                      ← MAIN COORDINATOR
│   └─ #[update] process_message(principal, text) → Response
│   └─ Routes to all modules
│   └─ Manages async execution
│
├── PERSONALITY LAYER
│   ├─ gospel.rs               ← Load & apply personality
│   ├─ safety.rs               ← 3-layer validation + flagging temp
│   └─ genesis_capsule.rs      ← Read genesis text files
│
├── KNOWLEDGE LAYER
│   ├─ knowledge_graph.rs      ← KG data structure + KML
│   ├─ memories.rs             ← QUERY/UPSERT wrapper
│   ├─ intelligence.rs         ← Build context from KG
│   └─ kml.rs                  ← Query language parser
│
├── ROUTING LAYER
│   ├─ orchestrator.rs         ← Classify intent
│   ├─ manager.rs              ← Session management
│   └─ neural_core.rs          ← Build prompt
│
├── API LAYER
│   └─ http.rs                 ← HTTPS outcalls (Anthropic + Flask)
│
├── FEATURE LAYER
│   ├─ workstations.rs         ← Parse UI commands
│   ├─ events.rs               ← Calendar + reminders
│   ├─ storage.rs              ← File quota + compression logic
│   ├─ skills.rs               ← Load WASMs
│   ├─ voice.rs                ← Voice preferences
│   └─ analytics.rs            ← Usage tracking
│
├── ADMIN LAYER
│   ├─ admin.rs                ← Flag processing, admin functions
│   └─ flagging.rs             ← Flag escalation logic
│
├── MEMORY LAYER
│   ├─ conversations.rs        ← Hot/warm/cold storage
│   ├─ heap_manager.rs         ← Memory organization
│   └─ stable_manager.rs       ← Persistent storage
│
├── SYNC LAYER
│   ├─ admin_db_sync.rs        ← Send flags, analytics
│   └─ user_db_sync.rs         ← Archive old conversations
│
└── types.rs                    ← Shared data structures
