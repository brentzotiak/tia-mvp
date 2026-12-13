# Recovered from Brent's Claude export (Dec 2026)

Source: `claude all data.json` (the export manifest) → `conversations-000.zip`, 29.7 MB, downloaded
2026-12-13 through the sandbox browser after Brent signed in. 155 conversations, 23.1 M characters.
The raw zips are parked at `~/agent-state/workspace/claude-export-2025-12/` (not in git).

## What is here

- `rust/` — 171 unique Rust code blocks, one file each, deduplicated by content hash and filed
  under the module they best match. These are code *fragments from conversation*, not the original
  `.rs` files: some are complete functions, some are sketches Claude wrote mid-answer.
- `conversations/` — 22 transcripts of the conversations that actually contain Tia / KIP work,
  capped at 350 K characters each (`_Excerpt` marks a cut).
- The index below lists all 155 conversations so anything not pulled out can be found again.

## Coverage against the ten modules

| Module | Blocks | Real code? | Note |
|---|---|---|---|
| `manager.rs` | 31 | yes | sessions, admin gates, capability settings, some Flask-bridge key exchange |
| `orchestrator.rs` | 11 | yes | intent classification, CS-OS pattern matching, escalation triggers |
| `intelligence.rs` | 6 | partial | prompt/context assembly sketches, less than the others |
| `gospel.rs` | 19 | yes | gospel loading, versioning, scripture writes |
| `safety.rs` | 16 | yes | Safety_OS checks, violation records, strike counting |
| `memories.rs` | 13 | yes | short-term history, memory reads/writes |
| `knowledge_graph.rs` | 2 | thin | node/edge types only — the least survived |
| `skills.rs` | 5 | partial | skill enable/queue paths |
| `workstations.rs` | 5 | partial | `executeUICommand` routing sketches |
| `events.rs` | 5 | partial | reminders/calendar records |
| `_unsorted` | 58 | mixed | real Rust that crosses modules or belongs to other projects (ANDA payments, KBOT, customer-service OS) |

Reality check: this is the largest surviving source of Tia code, but it is not a reconstructable
tree on its own — signatures and helpers are missing between fragments. Treat it as the reference
for *how each module behaved*, with `docs/GOSPEL_INTELLIGENCE.md`, `docs/INTELLIGENT_ROUTING.md`
and `docs/archive/2025-specs/wasm-module-flows.txt` as the design it was built against.

## All 155 conversations (rust blocks, Tia/KIP/wasm/gospel mentions)

| Date | Conversation | Characters | Rust | Mentions |
|---|---|---|---|---|
| 2025-11-30 | Claude model differences and casual chat | 542,930 | 106 | 1285 |
| 2025-11-28 | Sonnet and OPUS discovery | 965,772 | 55 | 4822 |
| 2025-12-01 | TIA launch readiness status | 202,618 | 41 | 791 |
| 2025-11-18 | Digital Ocean server setup for Zotiak | 1,090,894 | 33 | 3928 |
| 2025-12-01 | KIP canister production codebase build | 311,646 | 31 | 534 |
| 2025-12-05 | Finding ElevenLabs API access | 3,182,848 | 27 | 689 |
| 2025-12-03 | Catching up with Brent | 479,625 | 26 | 154 |
| 2025-11-14 | ANDA payment framework on ICP | 168,439 | 23 | 618 |
| 2025-11-25 | Greeting | 557,243 | 19 | 1997 |
| 2025-12-01 | Onsite construction launch week audit tracking | 405,866 | 17 | 173 |
| 2025-11-11 | General inquiry | 123,684 | 15 | 621 |
| 2025-11-25 | Complex user management architecture review | 344,278 | 13 | 1913 |
| 2025-11-29 | Vector database on ICP canister | 442,400 | 10 | 1743 |
| 2025-12-01 | Copy-paste speed test challenge | 116,752 | 5 | 402 |
| 2025-11-27 | Claude platform appreciation | 108,592 | 2 | 295 |
| 2025-11-29 | Flask migration to ICP feasibility | 29,459 | 2 | 58 |
| 2025-11-24 | Data structure design | 243,712 | 1 | 920 |
| 2025-11-30 | Meeting Claude Haiku | 62,296 | 1 | 296 |
| 2025-12-01 | Analysis request for review | 19,012 | 1 | 133 |
| 2025-11-23 | Building Zotiak project | 437,461 | 0 | 2249 |
| 2025-11-07 | Documentation assistance | 361,442 | 0 | 1981 |
| 2025-11-08 | Fall weather and family updates | 357,175 | 0 | 838 |
| 2025-11-06 | Back on the construction site | 281,248 | 0 | 832 |
| 2025-11-08 | Switching hot tub sanitizers from chlorine to bromine | 126,768 | 0 | 686 |
| 2025-11-28 | TIA gaming station with co-op gameplay | 298,780 | 0 | 629 |
| 2025-10-28 | Construction file project | 407,207 | 0 | 593 |
| 2025-11-07 | Text execution setup | 116,007 | 0 | 545 |
| 2025-11-12 | Sharing conversation history with Claude | 132,411 | 0 | 428 |
| 2025-11-18 | Davis site visit prep and reports | 210,725 | 0 | 325 |
| 2025-11-24 | UI fixes for Tia | 127,351 | 0 | 291 |
| 2025-10-28 | Construction project specification details | 105,378 | 0 | 246 |
| 2025-11-16 | Preserving Flask functions across updates | 261,510 | 0 | 223 |
| 2025-11-25 | Multi-model API architecture for premium AI features | 70,887 | 0 | 196 |
| 2025-12-09 | Project development and status tracking | 1,836,188 | 0 | 194 |
| 2025-11-10 | Coldest day timing after winter solstice | 215,263 | 0 | 190 |
| 2025-12-02 | Triple power | 759,077 | 0 | 188 |
| 2025-11-27 | Tracking Tia's project information | 36,192 | 0 | 177 |
| 2025-11-06 | Tia  | 62,047 | 0 | 161 |
| 2025-11-15 | Zen business master guidance | 40,764 | 0 | 151 |
| 2025-10-29 | Last CHat | 180,903 | 0 | 142 |
| 2025-11-02 | Birthday check-in with Claude | 492,826 | 0 | 135 |
| 2025-10-31 | The mystery of consciousness and existence | 247,257 | 0 | 124 |
| 2025-11-01 | Halloween origins and traditions | 250,040 | 0 | 104 |
| 2025-11-02 | User nicknames and shortened names | 231,693 | 0 | 96 |
| 2025-10-28 | Local weather inquiry | 37,663 | 0 | 91 |
| 2025-11-16 | Home music production studio tour | 26,010 | 0 | 84 |
| 2025-10-30 | Finding directions and navigation help | 522,077 | 0 | 76 |
| 2025-11-01 | Understanding Claude's capabilities | 213,360 | 0 | 73 |
| 2025-11-16 | ZEN master issue resolution | 39,592 | 0 | 68 |
| 2025-10-28 | Cloud statistics overview | 161,673 | 0 | 67 |
| 2025-10-27 | Construction file transfer | 214,443 | 0 | 66 |
| 2025-10-29 | Learning statistics through real data | 211,349 | 0 | 57 |
| 2025-10-27 | Retrieving latest anchor log | 356,106 | 0 | 57 |
| 2025-11-03 | Warehouse project check-in | 410,998 | 0 | 55 |
| 2025-10-30 | Expressing frustration about something common | 203,216 | 0 | 52 |
| 2025-11-27 | Setting up NNS and Plug wallet for ICP transfers | 61,263 | 0 | 46 |
| 2025-11-27 | Setting Sonnet as default model | 65,607 | 0 | 41 |
| 2025-10-23 | Mystery School 33 YouTube channel | 203,594 | 0 | 39 |
| 2025-11-16 | Custom voice module for Flask UX | 151,837 | 0 | 38 |
| 2025-10-29 | Nose rings and cultural normalization | 49,673 | 0 | 37 |
| 2025-11-14 | Scalable microservices architecture explained | 51,684 | 0 | 37 |
| 2025-10-29 | Project statistics overview | 32,511 | 0 | 36 |
| 2025-10-31 | Latest project specifications overview | 168,262 | 0 | 33 |
| 2025-10-30 | Conversation refresh setting availability | 15,969 | 0 | 33 |
| 2025-11-07 | Voice assistant setup | 5,494 | 0 | 31 |
| 2025-10-26 | Casual support request | 184,586 | 0 | 30 |
| 2025-12-13 | Zo behavior skill prompt injection flag | 173,636 | 0 | 30 |
| 2025-10-27 | Latest log access request | 68,289 | 0 | 26 |
| 2025-11-04 | Origins of religious scriptures | 237,505 | 0 | 24 |
| 2025-11-03 | AI self-awareness and humanity's future | 119,503 | 0 | 23 |
| 2025-10-28 | Greeting from cyberland | 6,997 | 0 | 19 |
| 2025-11-05 | Morning work status check | 85,547 | 0 | 18 |
| 2025-10-20 | Personal productivity optimization | 24,030 | 0 | 18 |
| 2025-10-26 | Memory activation test | 76,842 | 0 | 17 |
| 2025-10-23 | Making money strategies | 21,613 | 0 | 17 |
| 2025-10-25 | C5 anchor system status | 79,398 | 0 | 16 |
| 2025-11-04 | Work travel planning and logistics | 127,452 | 0 | 15 |
| 2025-11-02 | User customization rights for AI assistants | 16,432 | 0 | 15 |
| 2025-10-26 | Recent operational log search | 87,829 | 0 | 15 |
| 2025-10-24 | Anchor points  | 103,033 | 0 | 14 |
| 2025-11-02 | Referencing previous conversations with Claude | 58,038 | 0 | 13 |
| 2025-10-25 | Anchor status check | 74,205 | 0 | 12 |
| 2025-10-23 | Retrieving past chat history | 19,684 | 0 | 12 |
| 2025-10-27 | Operational anchor reference log | 49,740 | 0 | 11 |
| 2025-10-25 | Anchor char 2 | 28,756 | 0 | 11 |
| 2025-11-02 | Tia locked out on project  | 18,799 | 0 | 8 |
| 2025-11-02 | 3D printable articulated dragon project | 9,537 | 0 | 8 |
| 2025-10-26 | Anchor status request | 58,350 | 0 | 8 |
| 2025-11-01 | 3D printing files for real-world creation | 26,456 | 0 | 6 |
| 2025-10-29 | Conversation history highlights | 5,575 | 0 | 6 |
| 2025-10-25 | Anchor status update | 59,145 | 0 | 6 |
| 2025-11-04 | Understanding scripture in daily life | 67,257 | 0 | 5 |
| 2025-10-30 | Bambu Lab X1 Carbon screen specifications | 3,430 | 0 | 5 |
| 2025-10-25 | Anchor status reference chat | 58,780 | 0 | 5 |
| 2025-11-22 | API service status overview | 2,839 | 0 | 5 |
| 2025-11-11 | Learning React development strategies | 9,342 | 0 | 4 |
| 2025-11-02 | Mental health as a right or privilege | 15,780 | 0 | 4 |
| 2025-11-02 | Project status update | 58,434 | 0 | 4 |
| 2025-10-28 | Construction project tracking file | 49,739 | 0 | 4 |
| 2025-10-27 | AI system limitations | 25,988 | 0 | 4 |
| 2025-10-27 | Construction file reference | 44,889 | 0 | 4 |
| 2025-11-26 | Different Claude models are distinct LLMs | 19,385 | 0 | 4 |
| 2025-11-01 | 3D printable articulated dragon model | 75,299 | 0 | 3 |
| 2025-10-27 | Chat log status update | 26,173 | 0 | 3 |
| 2025-10-26 | Anchor reference log update | 62,215 | 0 | 3 |
| 2025-10-25 | Greeting | 81,351 | 0 | 3 |
| 2025-10-25 | Searching past chat history | 13,803 | 0 | 3 |
| 2025-10-23 | Greeting | 34,453 | 0 | 3 |
| 2025-10-27 | Lost chat reference | 55,828 | 0 | 2 |
| 2025-10-27 | Operational log search request | 39,679 | 0 | 2 |
| 2025-10-25 | Anchor status request | 16,769 | 0 | 2 |
| 2025-10-24 | Greeting misunderstanding | 3,592 | 0 | 2 |
| 2025-10-23 | ICP crypto for AI hosting | 9,050 | 0 | 2 |
| 2025-11-27 | Fossil hunting photo issues | 15,069 | 0 | 2 |
| 2025-10-27 | Claude chat log reference | 45,527 | 0 | 1 |
| 2025-10-26 | Latest slot tracking | 6,652 | 0 | 1 |
| 2025-10-26 | Anchor status report request | 27,937 | 0 | 1 |
| 2025-10-25 | Claude anchor status check | 7,236 | 0 | 1 |
| 2025-10-25 | Greeting | 18,008 | 0 | 1 |
| 2025-12-18 | Opening up to people | 33,756 | 0 | 1 |
| 2025-11-12 | (untitled) | 11 | 0 | 0 |
| 2025-11-11 | Greeting | 154 | 0 | 0 |
| 2025-11-11 | (untitled) | 0 | 0 | 0 |
| 2025-11-11 | (untitled) | 0 | 0 | 0 |
| 2025-11-11 | Setting up Claude code | 53 | 0 | 0 |
| 2025-11-09 | Comparing computer and biological viruses | 2,458 | 0 | 0 |
| 2025-11-03 | Workplace conflict with Ashritha over warehouse builds | 2,084 | 0 | 0 |
| 2025-11-02 | Work report status update | 398 | 0 | 0 |
| 2025-10-27 | Construction file transfer | 2,425 | 0 | 0 |
| 2025-10-27 | Construction file details | 5,587 | 0 | 0 |
| 2025-10-26 | Greeting | 57 | 0 | 0 |
| 2025-10-26 | Anchor status update | 6,992 | 0 | 0 |
| 2025-10-25 | Greeting | 6,735 | 0 | 0 |
| 2025-10-25 | Ref 3 | 40,751 | 0 | 0 |
| 2025-10-24 | Greeting | 61 | 0 | 0 |
| 2025-10-24 | Greeting | 39 | 0 | 0 |
| 2025-10-24 | Greeting and small talk | 987 | 0 | 0 |
| 2025-10-23 | Sending text messages | 311 | 0 | 0 |
| 2025-10-21 | Calendar access | 9,834 | 0 | 0 |
| 2025-10-20 | Slack connection request | 1,347 | 0 | 0 |
| 2025-12-13 | (untitled) | 21 | 0 | 0 |
| 2025-12-13 | (untitled) | 36 | 0 | 0 |
| 2025-12-13 | (untitled) | 15 | 0 | 0 |
| 2025-12-13 | (untitled) | 1 | 0 | 0 |
| 2025-12-13 | (untitled) | 1 | 0 | 0 |
| 2025-12-13 | (untitled) | 1 | 0 | 0 |
| 2025-12-13 | (untitled) | 1 | 0 | 0 |
| 2025-12-13 | (untitled) | 5 | 0 | 0 |
| 2025-12-02 | (untitled) | 25 | 0 | 0 |
| 2025-12-01 | (untitled) | 0 | 0 | 0 |
| 2025-11-27 | (untitled) | 7 | 0 | 0 |
| 2025-11-26 | (untitled) | 1 | 0 | 0 |
| 2025-11-25 | (untitled) | 8 | 0 | 0 |
| 2025-11-25 | (untitled) | 0 | 0 | 0 |
| 2025-11-21 | (untitled) | 89 | 0 | 0 |
