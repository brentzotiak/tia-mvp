# Tia — final architecture

**Revision:** 3 (checked against the 10-module "Haiku final arch" mapping; canonical module map added)
**Status:** living document · verified against the deployed canisters and `brentzotiak/tia-mvp` on 2026-12-13
**Owner:** Brent Waters (Zotiak LLC) · **Maintainer:** Spark
**Gospel version live:** 5.0 (personality gospel v4.0 + boundary rule) · **Canister:** `khojj-syaaa-aaaao-a4uja-cai`

This is the accurate picture, not the aspirational one. Where a module is planned but not built, it says so.

**Scope:** this document covers Tia only. KBOT is a separate project with its own canisters and its own deploy — nothing here applies to it.

---

## 1. What Tia is

A personal executive assistant whose identity, operating rules and learned corrections live **inside a canister on the Internet Computer**, not in a prompt on someone's server. The browser app talks to the canister directly; the canister holds the Gospel (frozen), Scripture (anchors under test), users, sessions and conversation memory. There is no droplet, no Flask, no database in the current path.

Two invariants drive every design decision:

1. **Gospel is frozen; Scripture is not.** Only the admin can promote an anchor from Scripture into Gospel. Tia may write Scripture herself; she may never write Gospel.
2. **The user leads.** Tia supports, suggests and executes; she never decides for the user and never writes as if she were them.

---

## 2. Canister map (live, mainnet)

| Role | Canister | Code | Controller(s) | Notes |
|---|---|---|---|---|
| Front end (React asset canister) | `or2rw-3aaaa-aaaao-a4urq-cai` | live, updated 2026-03-10 | `koncv…`, `p3ciz…` | Serves the SPA at `https://or2rw-3aaaa-aaaao-a4urq-cai.icp0.io/`; no server needed |
| **KIP — the brain and memory** | `khojj-syaaa-aaaao-a4uja-cai` | **live**, module `0xa45f27cd…`, 4.99 TC | `koncv…`, `p3ciz…` | Users, tokens, Gospel, Scripture, chat. See §3 |
| Manager / assistant runtime | `ezilw-jqaaa-aaaad-acvyq-cai` | live (2026-02-16) | `p3ciz…` | Original "brain" canister from the first architecture; not on the current chat path |
| Gospel/ledger helper | `tkhlo-syaaa-aaaao-qk34a-cai` | live (2026-02-20) | `p3ciz…` | Legacy artefact; Gospel now lives in KIP |
| Cycles wallet | `koncv-eqaaa-aaaao-a4uiq-cai` | live | `p3ciz…` | Holds the treasury (217 TC at last check); pays for deploys |

**Deploy identity:** `tia-secure` = principal `p3ciz-fddy6-p2sbb-hgv5i-4hloo-io64i-ttql3-mzpxh-qo7gk-d2zep-4qe`.
Its seed phrase is on paper at Brent's, and it is re-importable with `dfx identity import tia-secure <phrase-file> --seed-file --storage-mode plaintext`.

Identity anchors (not keys — these are Internet Identity principals' anchors, used for app login):
`1250475` = Brent's TIA admin anchor · `2889590` = Zotiak business anchor.

---

## 3. Inside the KIP canister (`backend/kip-wasm`)

Rust, `ic-cdk 0.13`, stable memory via `ic-stable-structures`. One crate, six stable maps, 31 exported methods.

### 3.1 Memory layout

| MemoryId | Map | Purpose |
|---|---|---|
| 0 | `USERS` | principal → `User` record |
| 1 | `SESSIONS` | principal → `SessionData` (start, last activity, temp files) |
| 2 | `STATE` | kv: `gospel`, `zo_gospel`, `gospel_version`, `admin`, `next_anchor_id` |
| 3 | `ANCHORS` | id → `Anchor` (scripture and promoted gospel anchors) |
| 4 | `HISTORY` | principal → last 20 `Turn`s (chat transcript) |

`post_upgrade()` takes no arguments: Gospel, admin and anchors are in stable memory, so upgrades never lose them, and the gospel is rolled forward automatically when `GOSPEL_VERSION` changes (see §7.3).

### 3.2 Module inventory

**Identity & users**
- `create_user(UserProfile) -> User` — first call after login; stores Gospel snapshot on the user record
- `get_user(principal)`, `update_profile(UserProfile)`
- `is_admin(principal) -> bool`, `get_user_count() -> u64`

**Tokens & billing surface**
- `get_token_balance(principal)`, `add_tokens(principal, n)`, `deduct_tokens(principal, n)`
- The UI shows a per-message fiat figure; **nothing deducts tokens yet** (see §9).

**Skills & capabilities**
- `toggle_skill(skill_id)`, `get_enabled_skills(principal)`
- `update_capabilities(CapabilitySettings)` — voice in/out, premium voice, video, image

**Safety & lockout**
- `add_violation(principal, type, description)` — escalation ladder (warning → 5 min → 30 min → 24 h → 48 h)
- `is_user_locked_out(principal)`

**Sessions**
- `start_session()`, `end_session()`, `get_session(principal)`

**Gospel (frozen)**
- `get_gospel()`, `get_zo_gospel()`, `get_gospel_version()`
- `update_gospel(text)` — admin only

**Scripture (anchors)**
- `Anchor { id, tier, title, pattern, correction, result, example, status, author, created_at, promoted_at, validated_by }`
- `add_anchor(tier, title, pattern, correction, result, example) -> id`
- `list_anchors(opt status)`, `get_anchor(id)`, `update_anchor(...)`, `delete_anchor(id)`
- `get_scripture()` — all anchors with status `scripture`, formatted
- `get_full_context()` — Gospel + Scripture + Zo Gospel, for a model prompt
- `promote_anchor(id)` — **admin only**: appends to Gospel, bumps version, flips status to `gospel`

**Chat (what the front end actually calls)**
- `send_message(text, modality, meta) -> variant { Ok: record { content, timestamp }, Err: text }`
  - `modality` is `variant { Text; Voice; Image; File; Command }` — reserved for voice/image routing
  - writes the exchange to `HISTORY`, answers from Gospel + Scripture (no LLM yet)
- `get_history() -> vec Turn`
- `get_stats() -> variant { Ok: record {}, Err: text }` — shape the UI expects; empty for now

**Admin**
- Single admin principal in state (`ADMIN_PRINCIPAL`, set to the deployer on install). A second admin (Brent's II anchor) is not yet mapped — see §9.

### 3.3 Anchor lifecycle

```
conversation
   │  user corrects ("no, keep it to two sentences")
   ▼
SCRIPTURE  ── editable, authored, status = "scripture"        ← written by Tia or by an admin
   │  admin promotes ("promote #12")
   ▼
GOSPEL     ── frozen, appended, version bumped, status = "gospel"   ← only an admin can do this
```

Tia's own promotion attempt is refused by the canister (`is_admin_caller()`), not by the prompt.

---

## 4. Front end (`frontend/`)

React 19 + Vite + Tailwind 4, `@dfinity/agent 3.4` for canister calls, Internet Identity for auth, Stripe for billing.

**Pages:** `Login.jsx` (II sign-in), `Signup.jsx`, `MainApp.jsx` (shell).
**Contexts:** `AuthContext` (II delegation, principal), `UserContext` (KIP user record), `ConversationContext` (messages).
**Tabs:** `ChatTab` (calls `send_message`), `ScriptureTab` (anchor list), `FilesTab`, `BrowserTab`, `SoftwareTab`.
**Services:** `services/kipCanister.js` (actor for KIP), `lib/canisters.js` (all canister IDs), `lib/adminPrincipals.js`, `lib/stripe.js`, `lib/plug.js`.
**Components:** voice in/out (`VoiceInput`, `TiaVoiceOutput`), `Settings`, `ProtectedRoute`.

The deployed bundle is **newer than this checkout**: it calls `send_message` and `get_stats`, which only exist in the canister as of 2026-12-13. Treat the deployed asset canister as the source of truth for the UI, and this repo for the canisters.

---

## 5. Request flows

**Sign in**
`browser → II (id.ai/authorize) → delegation → agent(principal) → KIP.get_user → create_user if absent → MainApp`

**Chat**
`ChatTab → KIP.send_message(text) → push Turn(user) → answer_from_gospel() → push Turn(tia) → {content, timestamp} → render`
Answer path: intent match (promote / scripture list / anchor format / identity / stats / help) → correction detection (writes an anchor) → Gospel section retrieval (keyword-scored) → persona fallback.

**Anchor**
`user correction → looks_like_correction() → write_scripture() → Anchor(status=scripture) → "Anchored as scripture #N"`

**Promotion**
`admin: "promote #N" → is_admin_caller() → gospel += format_anchor() → version bump → status=gospel`

---

## 6. Data model

```rust
User   { user_principal, profile: UserProfile, token_balance, skills_enabled,
         capabilities, integrations, violation_log, lockout_until, is_admin, tia_os_gospel }
UserProfile { name, email: opt, timezone, use_case, created_at }
Anchor { id, tier, title, pattern, correction, result, example, status, author,
         created_at, promoted_at: opt, validated_by: opt principal }
Turn   { role: "user" | "tia", text, at }
SessionData { user_principal, active_conversation, temp_files, session_start, last_activity }
```

Candid interface: `backend/kip-wasm/kip-wasm.did` (kept in step with `export_candid!`).

---

## 7. Operations

### 7.1 Build and deploy

```bash
# Rust toolchain (sandbox): rustup minimal + wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release -p kip-wasm

export DFX_WARNING=-mainnet_plaintext_identity
dfx canister install kip-wasm --network ic --mode upgrade \
  --wasm target/wasm32-unknown-unknown/release/kip_wasm.wasm \
  --identity tia-secure --yes
```

`--mode upgrade` preserves users, Gospel and anchors. `--mode reinstall` wipes them — only for a deliberately empty canister.

### 7.2 Cycles

`dfx canister deposit-cycles` draws from the **cycles ledger**, not ICP. Top up in two steps:

```bash
dfx cycles convert --amount 5 --network ic --identity tia-secure   # ICP → cycles ledger
dfx canister deposit-cycles 5T khojj-syaaa-aaaao-a4uja-cai --network ic --identity tia-secure
```

Current burn is tiny; 5 TC is years for this canister size.

### 7.3 Gospel roll-forward

`GOSPEL_VERSION` is a constant in the crate. On upgrade, `post_upgrade()` compares it with the stored version and rewrites the Gospel when they differ — so shipping a new Gospel is a code change plus a deploy, and it cannot silently drift from what is in the repo.

### 7.4 What not to do

- Don't put the deploy seed phrase anywhere but paper and the secret card; the sandbox holds `tia-secure` as a dfx identity, no phrase file.
- Don't `reinstall` a canister that has user data.
- Don't edit `gospel/*.md` expecting the live canister to change until a deploy happens.

---

## 8. Repository map

```
backend/kip-wasm/          the live canister (src/lib.rs, gospel/tia.md, gospel/zo.md, .did)
backend/vector-db-memory/  planned: 1536-dim embeddings store (code present, not deployed)
backend/vector-db-skills/  planned: skill vectors (code present, not deployed)
frontend/                  React app (see §4)
bridge/                    retired Flask bridge (Anthropic/OpenAI calls, SQLite) — not in the live path
docs/                      historical specs: master plan, billing, voice, user system, rollout
scripts/                   local/mainnet deploy helpers
ADMIN_IDENTITY.md          anchors, admin identity, deploy identity
DEPLOYMENT_STATUS.md       canister IDs, principals, wallet, DNS from the droplet era
```

---

## 9. Gaps, honestly

| Gap | Effect | Next step |
|---|---|---|
| No LLM behind `send_message` | Answers come from Gospel + Scripture only; no reasoning | ICP HTTPS outcall to OpenAI (or a thin proxy) behind the same method |
| `multi_device.rs` not built | Device registration, phone biometric, computer passphrase — none exist | New module + UI step (`Step3_ComputerSetup.tsx` is design-only) |
| Admin = deployer only | Brent can't promote from the web UI (different principal) | Add an admin *set*, map his II anchor principal |
| Token accounting cosmetic | UI shows $0.000001 per message; nothing debits | Debit in `send_message`, wire to Stripe top-ups |
| `get_stats` empty | Stats tab has nothing to show | Counts: users, anchors, messages, cycles |
| Scripture tab not wired to `list_anchors` | No UI for reviewing anchors | Bind to `list_anchors` + `promote_anchor` |
| Vector DBs not deployed | No semantic recall beyond keyword section match | Deploy `vector-db-memory`, add embeddings on anchor write |
| Voice/image modalities | `modality` accepted but ignored | Route by modality into new modules |

---

## 10. Document set and canonical status

The live truth is: **this file + the repo + the deployed canisters**.

Older documents that describe the same system with different assumptions (and should be treated as history, not spec): `docs/MASTER_PROJECT_PLAN.md`, `docs/ICP_CANISTER_SPECS.md`, `DEPLOY_CORRECT_ARCHITECTURE.md`, `ARCHITECTURE.md`, `FINAL_SUMMARY.md`, the Flask-era `bridge/` docs, and the several "final" gospel files circulated in 2025 (01 core principles, 02_GOSPEL_TIA_FINAL, 03_tia_gospel, GOSPEL_V4_1, TIA Personality gospel v4.0 — v4.0 is the one now live, plus the boundary rule).

Consolidating those into one ordered set with an old→new mapping is tracked as task #22.

---

## 11. Production target: six canisters

The handoff design Brent is working toward is deliberately fewer canisters than the earlier 16-canister sketch, and it keeps the front end where it is.

| # | Canister | Job | State today |
|---|---|---|---|
| 1 | `or2rw…` front end | React SPA, II login | live |
| 2 | **`ezilw…` KIP** | personality, Gospel, anchors, conversation orchestration, LLM calls | live code, but the deployed bundle calls `khojj…` instead |
| 3 | `khojj…` user store | accounts, tokens, sessions, per-user Gospel snapshot | live, now also carries chat + anchors |
| 4 | **USER_DB** | full conversation history, outside the hot path | not deployed |
| 5 | **API_PROXY `chj4z…`** | all HTTP/LLM traffic (Anthropic/OpenAI) so the KIP stays deterministic | existing canister, to be extended; Flask is the fallback bridge |
| 6 | **ADMIN_DB** | violation exports, admin analytics, 6-month retention | not deployed |

### 11.1 Stable-memory layout (production)

Fixed, generous offsets instead of packed buffers — 500 GB is available, so nothing is stingy:

| Region | Offset | Contents |
|---|---|---|
| Gospel | 0 – 1 MB | frozen operational + personality text |
| Safety_OS | 1 – 2 MB | personality coherence rules (not harm prevention) |
| Anchors | 2 – 3 MB | scripture anchors and promoted gospel anchors |
| Traits | 3 – 4 MB | per-user tone and preference patterns |
| Patterns | 4 – 5 MB | learned response patterns |
| Custom | 5 – 10 MB | user extensions, skills |
| Knowledge Graph | 10 MB – 500 GB | nodes, edges, user memory |

### 11.2 Two safety layers, not one

- **Anthropic's safety** — harm prevention, constitutional AI, illegal and violent requests. The model layer's job.
- **TIA Safety_OS** — "does this sound like Tia?" Personality coherence, Gospel matching, tone. The canister's job, and it never pretends to be harm prevention.

Conflating these was the main confusion in the earlier draft; the split is what makes the boundary rule (§1) enforceable *and* keeps the model answerable for harm.

### 11.3 Memory sync

Conversation state is synced to USER_DB **every four hours and on logout** (not at midnight UTC, which landed in Brent's working day). The hot path serves from heap; old conversations are fetched on demand — when a user asks about a past discussion, the KIP queries USER_DB and answers instead of saying it doesn't remember.

### 11.4 Failure behaviour

| Failure | Behaviour |
|---|---|
| Gospel load | fall back to last good copy, never a blank personality |
| LLM/API_PROXY failure | graceful message, no dead air |
| USER_DB failure | keep serving from heap, retry sync later |

### 11.5 Delta against what is live

| Target | Live today | Work |
|---|---|---|
| front end → `ezilw` | front end → `khojj` | decide one, then align (§4) |
| LLM via API_PROXY | no LLM at all | `http.rs` in the KIP + API_PROXY route |
| USER_DB for history | last 20 turns in KIP stable memory | deploy USER_DB, add sync |
| ADMIN_DB for violations | violations in the user record | deploy, export async |
| Fixed memory offsets | five `StableBTreeMap`s | migrate to the offset map |
| Safety_OS as coherence | persona rules only | add the coherence check |

---

## 12. Canonical module map (checked against the 10-wasm mapping)

This is the design the canisters were built for, module by module. Entry points on the KIP are `process_message(principal, text)`, `get_user_settings`, `get_conversations`, `get_user_context`, `open_workstation`, `create_file`, `upload_file`, `create_event`, `create_reminder`, `kg_query`, `kg_upsert`.

### 12.1 Inside the KIP — ten modules

| # | Module | Responsibility |
|---|---|---|
| 1 | `manager.rs` | session handling for a request: who is asking, what mode, what is allowed |
| 2 | `orchestrator.rs` | intent classification and routing to the right module |
| 3 | `intelligence.rs` | context building — Gospel, memory, skills, knowledge graph into one prompt |
| 4 | `gospel.rs` | personality and frozen rules; version awareness |
| 5 | `safety.rs` | Safety_OS: personality coherence, flagging, escalation, export to ADMIN_DB |
| 6 | `memories.rs` | short-term conversation, per-user memory, promotion to long-term |
| 7 | `knowledge_graph.rs` | nodes and edges (people, projects, events), `kg_query`/`kg_upsert` |
| 8 | `skills.rs` | load/queue skill wasm, daily check against SKILLS_DB |
| 9 | `workstations.rs` | the 15+ workstation UIs and `executeUICommand` routing |
| 10 | `events.rs` | reminders, calendar entries, scheduled openings |

Auxiliary modules in the same canister: `voice.rs` (TTS routing and preferences), `analytics.rs` (usage), `storage.rs` (file routing, quota), `admin.rs` (flagging, logging), `neural_core.rs` (prompt assembly).

### 12.2 The six canisters

| # | Canister | Job | Live? |
|---|---|---|---|
| 1 | `or2rw-3aaaa-aaaao-a4urq-cai` | front end, browser WASM, `sendMessage`, UI commands, asset loading | live |
| 2 | `ezilw-jqaaa-aaaad-acvyq-cai` | **KIP — the brain**: the ten modules above | live code (2026-02-16) |
| 3 | `chj4z-oaaaa-aaaao-a4v7q-cai` | **HTTP gateway**: every outbound call (Anthropic, Flask) | live code (2026-02-16) |
| 4 | USER_DB | files, long conversation storage | to deploy |
| 5 | ADMIN_DB | violation exports, logs, analytics, retention | to deploy |
| 6 | SKILLS_DB | Gospel versions, skill wasm distribution | to deploy |

Off-chain actors: the Anthropic API (reasoning) and an optional Flask backend for anything the canisters cannot do.

### 12.3 What this means against the live path

| Design | Live now | Note |
|---|---|---|
| KIP = `ezilw`, entry `process_message` | front end calls `khojj` → `send_message` | two lineages; `khojj` (kip-wasm) carries users, Gospel 5.0, anchors and chat, `ezilw` carries the ten-module brain |
| HTTP via `chj4z` | not used yet | the gateway exists and is funded; nothing calls it |
| USER_DB / ADMIN_DB / SKILLS_DB | not created | conversation history currently capped at 20 turns in KIP stable memory |
| Ten modules | none of the ten exist as files yet | this is the real build: the live canister is users + Gospel + anchors + chat |

**The decision that unblocks everything:** run the ten-module design inside `ezilw` (as designed, keeping `chj4z` for HTTP), or grow `khojj` into it. `ezilw` is the design's home and already has the entry points; `khojj` is where the Gospel, anchors and live chat actually are. Porting the Gospel/anchor layer into `ezilw` is the cleaner long-term move; pointing the front end at `khojj` is the faster one.
