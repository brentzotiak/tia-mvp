┌─────────────────────────────────────────────────┐
│ FRONTEND (Chat.tsx)                             │
├─────────────────────────────────────────────────┤
│ 1. User types: "Create a trap beat"            │
│ 2. Click send or press Enter                    │
│ 3. MessageInput.tsx → handleSend()              │
└─────────────────────────────────────────────────┘
                    ↓
        [Candid call to KIP]
                    ↓
┌─────────────────────────────────────────────────┐
│ KIP CANISTER (lib.rs)                           │
├─────────────────────────────────────────────────┤
│ #[update] process_message(principal, text)     │
│                                                  │
│ STEP 1: GATEKEEPER (safety.rs)                 │
│   └─ check_if_flagged(principal)               │
│   └─ 2-5ms cached check                        │
│   └─ If locked: return "Account locked"        │
│   └─ If clean: proceed ✓                       │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 2: SESSION LOAD (manager.rs)              │
├─────────────────────────────────────────────────┤
│   └─ Load user session from heap               │
│   └─ Load preferences from stable              │
│   └─ Get current workstation state             │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 3: INTENT CLASSIFICATION (orchestrator.rs)│
├─────────────────────────────────────────────────┤
│   └─ Parse: "Create a trap beat"               │
│   └─ Detect: WorkstationCommand                │
│   └─ Target: MusicStudio                       │
│   └─ Action: CreateBeat(genre: "trap")         │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 4: CONTEXT BUILDING (intelligence.rs)     │
├─────────────────────────────────────────────────┤
│   └─ Query KG (knowledge_graph.rs):            │
│       "QUERY memories WHERE topic='music'       │
│        AND recency > 7 LIMIT 5"                 │
│   └─ Result: "User prefers 140 BPM trap"       │
│   └─ Load gospel personality (gospel.rs)        │
│   └─ Load relevant conversations (last 3)       │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 5: DECISION - CHECK COMPLEXITY            │
├─────────────────────────────────────────────────┤
│   IS GOSPEL PATTERN MATCH?                     │
│   └─ Check: "create trap beat" pattern         │
│   └─ Found in gospel.txt? YES! ✓               │
│   └─ Route: LOCAL (no LLM needed)              │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 6: LOCAL EXECUTION (workstations.rs)      │
├─────────────────────────────────────────────────┤
│   └─ parse_ui_command("create trap beat")      │
│   └─ Generate UI command JSON:                 │
│       {                                         │
│         workstation: "MusicStudio",             │
│         action: "createBeat",                   │
│         params: {                               │
│           genre: "trap",                        │
│           bpm: 140,                             │
│           pattern: [kick, snare, hihat]         │
│         }                                       │
│       }                                         │
│   └─ Cost: $0.000001 (Gospel = FREE!)          │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 7: SAVE CONVERSATION (conversations.rs)   │
├─────────────────────────────────────────────────┤
│   HOT STORAGE (Heap):                          │
│   └─ Add to user's conversation list           │
│   └─ Message: "Create a trap beat"             │
│   └─ Response: UI command JSON                 │
│   └─ Timestamp: now                             │
│   └─ Cost: $0.000001                            │
│   └─ Stays in heap for 2 days                  │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 8: UPDATE KNOWLEDGE GRAPH                 │
├─────────────────────────────────────────────────┤
│   └─ KML: "UPSERT memory                       │
│            SET topic='music preferences'        │
│            SET value='creates trap beats'       │
│            SET timestamp=now"                   │
│   └─ Stored in stable memory                   │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│ STEP 9: RETURN TO FRONTEND                     │
├─────────────────────────────────────────────────┤
│   Response {                                    │
│     type: "ui_command",                         │
│     workstation: "MusicStudio",                 │
│     action: "createBeat",                       │
│     params: {...},                              │
│     message: "Creating your trap beat!"         │
│   }                                             │
└─────────────────────────────────────────────────┘
                    ↓
        [Response to Frontend]
                    ↓
┌─────────────────────────────────────────────────┐
│ FRONTEND (Chat.tsx)                             │
├─────────────────────────────────────────────────┤
│ 10. Receive response                            │
│ 11. ui_command_executor.ts:                     │
│     └─ executeUICommand(response)               │
│     └─ Switch to MusicStudio workstation        │
│     └─ Call MusicStudio.createBeat(params)      │
│                                                  │
│ 12. MusicStudio.tsx:                            │
│     └─ Create drum track                        │
│     └─ Add kick on beats 1, 7, 13               │
│     └─ Add snare on beats 5, 13                 │
│     └─ Add hi-hat on 16th notes                 │
│     └─ Set tempo to 140 BPM                     │
│     └─ Press play                               │
│                                                  │
│ 13. Display: "✓ Trap beat created!"            │
└─────────────────────────────────────────────────┘
