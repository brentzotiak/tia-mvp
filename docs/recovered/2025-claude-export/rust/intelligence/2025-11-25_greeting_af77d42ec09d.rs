┌─────────────────────────────────────────────────┐
│ FRONTEND                                        │
├─────────────────────────────────────────────────┤
│ User: "Analyze my warehouse blueprint and       │
│        suggest cost optimizations based on       │
│        current steel prices"                     │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ KIP - GATEKEEPER (safety.rs)                   │
├─────────────────────────────────────────────────┤
│ ✓ User not flagged, proceed                    │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ KIP - ORCHESTRATOR                              │
├─────────────────────────────────────────────────┤
│ Intent: ComplexAnalysis                         │
│ └─ Not in Gospel patterns                       │
│ └─ Requires: LLM + Web search                   │
│ └─ Route: ANTHROPIC via http.rs                │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ KIP - INTELLIGENCE (intelligence.rs)            │
├─────────────────────────────────────────────────┤
│ Build context:                                  │
│ 1. Query KG:                                    │
│    "QUERY files WHERE name LIKE 'warehouse'     │
│     AND type='pdf' LIMIT 5"                     │
│    └─ Found: warehouse-blueprint.pdf            │
│                                                  │
│ 2. Query KG:                                    │
│    "QUERY memories WHERE topic='warehouse'      │
│     ORDER BY recency LIMIT 10"                  │
│    └─ Found: "50,000 sq ft warehouse"           │
│    └─ Found: "Budget: $2.5M"                    │
│    └─ Found: "Completion: Dec 2025"             │
│                                                  │
│ 3. Load last 3 conversations                    │
│    └─ Hot storage (heap) - instant              │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ KIP - NEURAL CORE (neural_core.rs)             │
├─────────────────────────────────────────────────┤
│ Build enhanced prompt:                          │
│                                                  │
│ SYSTEM:                                         │
│ - Gospel personality (from genesis_capsule)     │
│ - User name: "Brent"                            │
│ - Current project: "Warehouse Build"            │
│ - Relevant memories: [list]                     │
│ - Attached file: warehouse-blueprint.pdf        │
│                                                  │
│ USER MESSAGE:                                   │
│ "Analyze my warehouse blueprint and suggest     │
│  cost optimizations based on current steel      │
│  prices"                                        │
│                                                  │
│ INSTRUCTIONS:                                   │
│ - Search web for current steel prices           │
│ - Analyze blueprint dimensions                  │
│ - Calculate material costs                      │
│ - Suggest 3-5 optimizations                     │
│                                                  │
│ Total tokens: ~1,500 (compressed context!)      │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ KIP - HTTP MODULE (http.rs) ← INSIDE KIP!      │
├─────────────────────────────────────────────────┤
│ #[update] async fn call_anthropic(prompt)      │
│                                                  │
│ 1. Build HTTPS request:                         │
│    POST https://api.anthropic.com/v1/messages   │
│    Headers:                                     │
│      x-api-key: [from env]                      │
│      anthropic-version: 2023-06-01              │
│    Body: {                                      │
│      model: "claude-sonnet-4-20250514",         │
│      max_tokens: 4096,                          │
│      messages: [...prompt...]                   │
│    }                                            │
│                                                  │
│ 2. Execute ICP HTTPS outcall                    │
│    └─ Wait for response (2-5 seconds)           │
│                                                  │
│ 3. Parse response:                              │
│    └─ Extract text from JSON                    │
│    └─ Track tokens used                         │
│    └─ Calculate cost ($0.045)                   │
│                                                  │
│ 4. Return to caller                             │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ KIP - SAVE EVERYTHING                           │
├─────────────────────────────────────────────────┤
│ 1. conversations.rs:                            │
│    └─ Save full conversation to HOT (heap)      │
│    └─ Input: 1,500 tokens                       │
│    └─ Output: 800 tokens                        │
│    └─ Total: 2,300 tokens                       │
│                                                  │
│ 2. knowledge_graph.rs:                          │
│    └─ Extract new learnings:                    │
│        "UPSERT memory                            │
│         SET topic='steel prices'                 │
│         SET value='$950/ton as of Nov 2025'     │
│         SET source='web search'"                 │
│    └─ "UPSERT memory                            │
│         SET topic='warehouse optimization'       │
│         SET value='reduce column spacing by 2ft' │
│         SET confidence=0.85"                     │
│                                                  │
│ 3. analytics.rs:                                │
│    └─ Log cost: $0.045                          │
│    └─ Log tokens: 2,300                         │
│    └─ Queue for ADMIN_DB sync (every 4 hours)   │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ FRONTEND                                        │
├─────────────────────────────────────────────────┤
│ Display response:                               │
│                                                  │
│ "I analyzed your warehouse blueprint and        │
│  checked current steel prices ($950/ton).       │
│                                                  │
│  Here are 5 cost optimizations:                 │
│                                                  │
│  1. Reduce column spacing from 30ft to 28ft     │
│     Savings: ~$45,000 in steel                  │
│                                                  │
│  2. Use HSS columns instead of W-shapes         │
│     Savings: ~$32,000                           │
│                                                  │
│  3. Optimize roof truss design                  │
│     Savings: ~$28,000                           │
│                                                  │
│  ... etc ..."                                   │
│                                                  │
│ [View detailed analysis] [Save recommendations] │
└─────────────────────────────────────────────────┘
