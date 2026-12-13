# Tia ten-module build — status, provenance, evidence

Built and deployed 2026-12-13 on branch `gospel-scripture-canister` (remote
`brentzotiak/tia-mvp`).

| | |
|---|---|
| Canister (KIP) | `khojj-syaaa-aaaao-a4uja-cai` |
| Module hash | `0xd903992a5b836e83fa67254d30df6b5100921e72c251a2ec89c698ff784ff177` |
| Wasm | 1.73 MB (`kip-wasm`, `wasm32-unknown-unknown --release`) |
| Unit tests | 51 passing (`cargo test -p kip-wasm`) |
| Stable memory | 95.6 MB, flat across calls (36 MB before the module stores existed) |
| Cycles | 4.90 TC |
| Front end | untouched (`send_message` unchanged in shape, now answered by the modules) |

`process_message(principal, text)` runs the design's order and returns a trace:
manager → safety gate → orchestrator → intelligence → the owning module → safety
validation → memories. Each intent is dispatched to the module that owns it; the
old `answer_from_gospel` catch-all is gone from `lib.rs`.

```
"trace": ["manager:guest", "safety:gate_ok",
          "orchestrator:workstation/rule_layer/browser@92",
          "intelligence:2516c/12000c",
          "workstations:workstations:opened",
          "safety:ok", "memories:20t"]
```

## Later the same night: Software Center, Game Station, Files (2026-12-13)

`docs/QA_STATUS.md` is the record of the next pass: the Music Studio rack made real
(WebAudio graph, canister-saved chain, offline WAV export), the Game Station (seven
Tia-led chat games in `modules/games.rs` + Chess and Checkers), the Software Center's
ten workstations, the three Settings sections and a real file upload. `workstations.rs`
now carries the spec's ten Software Center ids plus six app surfaces — the old
`vst_rack`/`todo`/`code` ids are aliases, not lost. New stores: MemoryId 12 (FILES),
13 (GAMES); new module 11 `games.rs`.

Long-standing rule from this pass: **no dead tiles** — a surface that does not work
says what it needs, in the same sentence the canister returns for it.

## Where each module's data lives

One stable map per module, the wasm equivalent of the design's fixed offsets
(§12: Gospel 0–1 MB, Safety_OS 1–2 MB, … Knowledge Graph 10 MB–500 GB).

| MemoryId | Map | Owner |
|---|---|---|
| 0 | USERS | lib.rs |
| 1 | SESSIONS | manager |
| 2 | STATE | gospel text, counters, migration flags |
| 3 | ANCHORS | gospel (scripture) |
| 4 | HISTORY | memories (turns) |
| 5 | KG | knowledge_graph (nodes, edges, adjacency) |
| 6 | EVENTS | events (reminders, calendar) |
| 7 | SKILLS | skills (registry, queue) |
| 8 | WORKSTATIONS | workstations (open state, usage) |
| 9 | SAFETY | safety (rules, flags, account state, ADMIN_DB outbox) |
| 10 | MEMORY | memories (digest) |
| 11 | BROWSER | browser (pages, cache, tabs) |
| 12 | FILES | files (metadata + bytes) |
| 13 | GAMES | games (round state, board, counters) |

Upgrade migration moves the scaffold's shared `STATE` keys (`kg:*`, `ev:*`) into
the module maps once, guarded by markers. Verified live: the scaffold's
`Brent Waters` node and its `Weekly health line` reminder both came across.

---

## 1. manager — wired

**Recovered.** `handle_request(user)` → `Session{user, active, last_active}`, the
30-minute idle timeout, and the capability set from the settings-UI spec
(`docs/recovered/2025-claude-export/conversations/2025-12-01_tia-launch-readiness-status.md`,
module map).

**Rebuilt from spec.** The per-turn `prepare()` that resolves identity, mode,
capabilities, timezone and session in one read; `require_admin` /
`require_capability` as the single gates other modules call.

**Missing.** Nothing in scope. Sessions are the deployed `SESSIONS` map; the
design's load-balancing/throttle is not implemented (no queue exists yet).

**Evidence.** `manager:guest` in every trace; the session is created and touched
by `prepare` (live `get_session` reflects it). Tests:
`manager::{modes_label_and_known, session_timeout_is_thirty_minutes}`.

## 2. orchestrator — wired

**Recovered.** The `classify` → `Intent` shape and the "pattern match first,
default to the model" order from
`rust/orchestrator/2025-11-30_claude-model-differences-and-casual-ch_1afb8e8d7303.rs`
(`Orchestrator::classify`) and `..._0457b949567c.rs`. Those fragments route a
customer-service bot's tiers; the CS-OS business tiers are KBOT and deliberately
not imported (ARCHITECTURE_FINAL §12.3).

**Rebuilt from spec.** The cue tables (Tia's own rule-layer vocabulary plus the
NL library), scoring, three tiers from `docs/GOSPEL_INTELLIGENCE.md` §6
(gospel / browser / llm), parameter extraction (`workstation`, `time_text`,
fact triple, `skill`), and the 95/5 counters. Threshold `RULE_THRESHOLD = 55`.

**Missing.** The model path itself: `strategy = model` is flagged, counted, and
answered by an honest fallback. Wiring it is the `chj4z` step below.

**Evidence.** Live `route_stats` → `(19, 2, 90)`: 19 rule-layer, 2 model, 90 % on
the rule path since the counters existed. `route_preview("why do you think
clients keep pushing the inspection date back")` → `intent=open, strategy=model,
tier=llm, confidence=0`. Tests: ten in `orchestrator::tests`, including
`commands_beat_correction_words`, `workstation_routes_to_browser_tier`,
`open_message_is_flagged_for_the_model`.

## 3. intelligence — wired

**Recovered.** `build_context(user, message) -> UserContext` and the section list
("QUERY KG for projects / relationships / topics") from the launch-readiness
transcript; `rust/intelligence/` holds only prompt-assembly sketches.

**Rebuilt from spec.** The budget algorithm and section weights. Nine sections
(identity, task, route, gospel, scripture, facts, memory, skills, workstation)
admitted by priority under a 12 000-character ceiling; a section that does not
fit is truncated and marked, never allowed to overflow. `model_prompt()` returns
the exact block for the model path.

**Missing.** A model to consume it — see "the model path" below.

**Evidence.** `intelligence:2516c/12000c` in traces; live `route_preview` shows
the per-section character counts and a `model_prompt_head` beginning
`You are Tia … [model-path: chj4z-oaaaa-aaaao-a4v7q-cai]`. Tests:
`budget_is_never_exceeded`, `model_prompt_names_the_seam`, `clip_marks_truncation`.

## 4. gospel — wired

**Recovered.** The `Anchor` record (12 fields), NR1/NR2/PROFESSIONAL tiers, the
"anchor starts as scripture, promotion freezes it" rule and the Gospel section
splitter. Sources: `rust/gospel/` (19 blocks) and the launch-readiness transcript's
`load() / apply_personality() / match_pattern()` contract.

**Rebuilt from spec.** The phrase tables' selection (the NL library is plain text
in `docs/NL_PATTERN_LIBRARY.md`), the version-migration path, and the move of the
anchor store out of the crate root. Scripture writes surface here now:
`add_anchor`, `update_anchor`, `delete_anchor`, `promote`, `write_scripture`
(with duplicate suppression), plus `handle_scripture` for listing / format /
promotion / auto-anchor. `lib.rs` only delegates.

**Missing.** Nothing in scope. The Gospel text itself is unchanged — Tia's voice
is still `gospel/tia.md` + `gospel/tia_v41.md`, emoji included.

**Evidence.** Live correction → `#3 is already in scripture with that rule — I
haven't written a second copy.` (duplicate suppression firing); a new correction
writes an anchor and says so; `promote #3` as admin → `#3 is Gospel now — frozen`
(admin gate passes for the deployer), a non-admin gets the refusal. `get_scripture`
returns the stored anchors. Tests: `tier_normalisation`,
`phrase_picker_is_bounded_and_varied`, `titles_clip_at_seven_words`,
`frozen_rules_are_addressable`.

## 5. safety — wired

**Recovered.** `check_if_flagged` / `record_flag` / rule validation contract and
the 2–5 ms gatekeeper requirement (`rust/safety/2025-12-01_copy-paste-speed-test-challenge_34a1f9a27f52.rs`),
the strike/escalation ladder (`..._tia-launch-readiness-status_baa444a9bdc9.rs`),
and the ADMIN_DB export signature `export_violation_from_kip(user, violation_type,
strike, timeout_minutes, summary, verbatim)` — the `FlagRecord` fields follow it.

**Rebuilt from spec.** The rule table's contents (seeded from the Gospel's "What
I Don't Do" list and the frozen anchors), the pure `evaluate()` scorer, the
structural checks (empty, overlong, shouting, triple repeat), and the outbox
batch.

**Missing.** ADMIN_DB itself. The seam is named and does not pretend:
`ADMIN_DB_SEAM = "ADMIN_DB"`, `safety_export()` builds the batch,
`safety_flush()` returns *"ADMIN_DB is not deployed — N flag(s) are held in the
outbox"*. Flags and export are admin-only.

**Evidence.** Live `safety_rules()` returns the seeded rules; `safety_status()` →
zero strikes; `safety_flags(5)` → `[]` (no reply has crossed a boundary). Tests:
`boundary_claim_blocks`, `disclaimer_is_a_soft_flag`,
`empty_reply_is_a_coherence_block`, `escalation_ladder`, `looping_output_is_caught`.

## 6. memories — wired

**Recovered.** `Turn`, the 20-turn cap and the `get_relevant / upsert / compress`
shape (`rust/memories/`, and the `StableBTreeMap<Principal, UserData>` store sketch).

**Rebuilt from spec.** The rolling digest (8 lines / 1 200 chars per principal)
for what falls off the cap, and the proposal scoring. `CAP = 20` is unchanged, and
`trim` never splits an exchange.

**Missing.** USER_DB. `memories::archive()` refuses by name (*"USER_DB is not
deployed yet — nothing was archived"*); the long-term tier stays a seam.

**Evidence.** Live `memory_summary()` → `20 turns of 20 short-term context` plus
digest lines from earlier sessions; `promotion_candidates()` → `[]` (no rule-shaped
turn in the current window). Tests: `trim_keeps_the_newest_and_never_splits_an_exchange`,
`trim_is_a_no_op_under_the_cap`, `promotion_finds_rules_not_questions`,
`short_rule_phrases_are_not_candidates`.

## 7. knowledge_graph — wired

**Recovered.** Only the node/proposition *types* survived (2 blocks,
`rust/knowledge_graph/`), so this is the thinnest recovery and mostly rebuilt.

**Rebuilt from spec.** Nodes (id, kind, label, props, mentions), edges, and
indexed adjacency (`o:` / `i:` keys) so a neighbour query is a prefix read, not a
scan; `upsert` / `upsert_with` / `link` / `unlink` / `neighbours` / `search` /
`describe`; a KML subset `QUERY Kind(subject, relation, object)` with `*`
wildcards; fact extraction for "my brother is Dave", "Dave is my brother",
"remember that … is …", "call me …", "I work at …", "I'm building …"; name-case
preserved so a person is a person.

**Missing.** The design's full KML language and any semantic/vector query. The
10 MB–500 GB offset is where it moves when it outgrows the shared store.

**Evidence.** Live: `process_message("my brother is Dave")` → `Kept: You
—brother→ Dave. That's in the graph now — 4 facts in all.`; `kg_query("QUERY
person(*, *, *)")` → `["Dave [person]", "You [person]", "Brent Waters [person]"]`;
`kg_query("QUERY * (you, brother, *)")` → `["You —brother→ Dave"]`;
`kg_neighbours("dave")` → `["← brother from You"]`; `kg_stats()` → `(4, 1)`.
Tests: `kml_parses_node_and_proposition_queries`, `kind_hint_prefers_people_for_proper_nouns`,
`slugs_are_stable_and_readable`, `subject_extraction`.

## 8. skills — wired (definitions; no compiled wasm)

**Recovered.** `load_workstation_wasm`, `check_for_updates`, `register_skill`
(`rust/skills/`) — signatures without bodies.

**Rebuilt from spec.** The registry, the queue, cue routing, and the enable path
through the user record. The registry now comes from `skills/`: each
`skills/<name>/SKILL.md` is compiled in (`include_str!`), its front matter gives
the name and description, and the body is the skill's instructions
(`instructions(id)`). Loaded: `tia-project-context`, `communication-modes`,
`pm-assistant-for-ai`, `email-reader-triage`, `meme-tag-system-web`,
`file-structure-reference`, `opus-vs-sonnet-compression-levels`. Eight
module-backed skills (gospel, scripture, knowledge_graph, reminders,
workstations, research, media, voice) sit beside them.

`skills/zo-behavior-web/SKILL.md` is **not** registered — it is Brent's own
behaviour spec, not Tia's skill, and Tia's voice comes from her Gospel files.

**Missing.** Compiled skill wasm and SKILLS_DB distribution. No skill has been
compiled to wasm; `daily_check()` says so: *"7 skill definition(s) loaded from
skills/, 8 implemented in the canister. SKILLS_DB is not deployed — no compiled
skill wasm is distributed yet, and nothing is queued."*

**Evidence.** Live `skills_registry()` → 15 entries, 7 with
`source=skill-file` and instruction bodies of 3 107–10 185 characters; the
`zo_behavior_is_not_tia_skill` test pins the exclusion. Tests:
`every_defined_skill_parses_its_front_matter`, `body_starts_after_the_front_matter`,
`module_skills_declare_their_capabilities`.

## 9. workstations — wired

**Recovered.** `parse_ui_command`, `validate_command`, `route_heavy_compute`
sketches and the entry-point list (`rust/workstations/`, launch-readiness).

**Rebuilt from spec.** The 15-workstation table with cues, the open-state store
per caller, usage counts, the capability gate (image/video/audio surfaces need
the matching capability), and `parse_ui_commands` for replies that describe an
opening.

**Missing.** `executeUICommand` on the front end and the Flask heavy-compute
route. The canister returns the command; nothing consumes it yet. (The deployed
or2rw bundle has no BrowserTab — that is the open fork in
`notes/tia-icp-status.md`.)

**Evidence.** Live `process_message("open the browser and load example.com")` →
`Browser / Web is open. Tabs are yours to drive…`, trace
`workstations:workstations:opened`, `tier=browser`, and `ui_command =
["open:browser:open the browser and load example.com"]`. `active_workstation()`
returns the open surface; `workstation_catalog()` lists 15 with `opens` counts.
Tests: `routes_plain_commands`, `cues_for_tolerates_labels_and_ids`,
`parses_ui_commands_out_of_prose`, `premium_surfaces_declare_a_capability`.

## 10. events — wired

**Recovered.** `Reminder` fields, `check_reminders()` ("reminders WHERE time <=
now") and the daily/weekly/weekdays roll-forward.

**Rebuilt from spec.** The calendar store, the three indexes (by id, by owner, by
time), and the time parser: "tomorrow at 9", "in 30 minutes", "friday at 2pm",
"tonight", "next week", weekday roll-forward, timezone conversion from the
caller's profile (`clock::offset_minutes`, `clock::label`).

**Missing.** A timer. The canister has none, so `due_reminders()` is what the
front end (or a future heartbeat) fires; nothing fires on its own. DST is
approximated by month (±1 h for a few days a year).

**Evidence.** Live `process_message("remind me to call Dave tomorrow at 9")` →
`Set: "Call Dave" for 9:00 AM UTC. Reminder #4.` (UTC because the test principal
has no profile timezone) with `events:events:created` in the trace;
`my_reminders()` returns the stored reminders with owner and recurrence;
`due_reminders()` returns the migrated scaffold reminder. Tests:
`parses_tomorrow_at_nine_local` (asserts `9:00 AM MT` for a Denver profile),
`parses_in_minutes_and_hours`, `parses_pm_and_half_hours`, `weekday_rolls_forward`,
`weekday_roll_skips_the_weekend`, `titles_drop_the_time_phrase`,
`refuses_vague_time`.

---

## The model path (stage two, not deleted)

`tia-project-context` says every TIA interaction flows through Anthropic. The
live canister is deliberately stage one: Gospel + scripture + modules, zero model
calls. Stage two is prepared, not open:

- `intelligence::MODEL_SEAM = "chj4z-oaaaa-aaaao-a4v7q-cai"` and
  `ContextBundle::model_prompt()` produce the exact prompt.
- `orchestrator` counts the 5 % and flags `strategy=model`, `tier=llm`.
- `gospel::respond` answers the model path with an honest limit today, and the
  reply is honest that the reasoning layer is not wired.

## What is still missing

1. **Model call** through `chj4z` (prompt ready; no HTTP call, no key in the repo).
2. **USER_DB, ADMIN_DB, SKILLS_DB** canisters — three named seams, each refusing
   by name with what is held.
3. **Compiled skill wasm** and distribution (definitions are in; wasm is not).
4. **Front-end `executeUICommand`** and the BrowserTab, so `ui_command` does
   something on or2rw (needs Brent's say-so to deploy over the live app).
5. **A timer/heartbeat** for reminders and the 4-hour sync.
6. **Admin mapping**: the canister's admin is the deployer principal
   (`p3ciz…`), not Brent's II anchor (`1250475`).

## Reproducing the evidence

```bash
export PATH=/tmp/rust/cargo/bin:$PATH CARGO_HOME=/tmp/rust/cargo RUSTUP_HOME=/tmp/rust/rustup
cargo test -p kip-wasm                                   # 51 tests
cargo build --target wasm32-unknown-unknown --release -p kip-wasm

DFX_WARNING=-mainnet_plaintext_identity ~/.local/share/dfx/bin/dfx canister install kip-wasm \
  --network ic --mode upgrade --wasm target/wasm32-unknown-unknown/release/kip_wasm.wasm \
  --identity tia-secure --yes

DFX_WARNING=-mainnet_plaintext_identity ~/.local/share/dfx/bin/dfx canister call \
  khojj-syaaa-aaaao-a4uja-cai module_status '()' --network ic --identity tia-secure \
  --candid backend/kip-wasm/kip-wasm.did --output json

# one intent per module:
#   process_message (principal "…", "hey")                                  → gospel greeting
#   process_message (principal "…", "my brother is Dave")                   → knowledge_graph write
#   process_message (principal "…", "who is Dave")                          → knowledge_graph read
#   process_message (principal "…", "remind me to call Dave tomorrow at 9") → events
#   process_message (principal "…", "open the browser")                     → workstations
#   process_message (principal "…", "no, keep it to two sentences next time")→ gospel scripture
#   process_message (principal "…", "promote #3")                           → admin gate
#   process_message (principal "…", "why do clients keep pushing the date") → model tier
```

Note: argument text must use `principal "p3ciz-…"` syntax; `send_message` keeps
its old signature and now answers through the same pipeline.

---

# 13. The three storage canisters (2026-12-13, later the same day)

The §12.2 seams that were "not deployed" exist now as real canisters on the IC,
funded from the cycles wallet `koncv-eqaaa-aaaao-a4uiq-cai`, controllers
`tia-secure` (`p3ciz-…-4qe`) and the wallet — the same pair that controls the KIP.

| Canister | Id | Cycles | Crate |
|---|---|---|---|
| USER_DB | `ysqpn-raaaa-aaaao-bbxva-cai` | ~0.70 TC | `backend/user-db` |
| ADMIN_DB | `yvrjz-4yaaa-aaaao-bbxvq-cai` | ~0.70 TC | `backend/admin-db` |
| SKILLS_DB | `yawyu-5qaaa-aaaao-bbxwa-cai` | ~0.70 TC | `backend/skills-db` |

Each has a hand-written Candid file (`backend/<name>/<name>.did`) and one job.

## 13.1 What each one holds and who may touch it

**USER_DB** — long-term conversation, outside the hot path. `archive_batch`
(principal, turns, digest lines), `get_turns` (principal + time range, newest
first, `next_before` for paging), `search_turns`, `get_digest`, `put_kg_backup` /
`get_kg_backup` (the "knowledge graph backup (compressed)" step), `stats`.
Writes: the KIP only (`set_writer`, controllers can re-point it). Reads: the KIP
and its controllers — this is users' conversation content, not a public store.

**ADMIN_DB** — the audit trail. `export_violation_from_kip(batch)` takes the KIP's
outbox as the recovered `FlagRecord` set; `log_activity` takes activity entries;
`analytics` answers aggregate reads (total, 24 h and 7 d windows from hourly
buckets, distinct principals, by type); `get_flags` is the admin review read;
`purge_before` is the six-month retention job. Writes: the KIP and controllers.

**SKILLS_DB** — Gospel versions and skill distribution, the design's bidirectional
daily sync. `publish_gospel` / `latest_gospel` / `gospel_versions`; `register_skill`
/ `latest_skills(since)` / `get_skill` / `registry` for "latest versions for
download"; `upload_skill` / `my_uploads` / `pending_uploads` / `publish_upload` for
user-created skills (an upload lands unpublished; an admin publishes it). Reads are
open to any authenticated caller (`Principal::anonymous()` is refused).

## 13.2 What the KIP does now (the seams are calls, not refusals)

| Seam | Before | Now |
|---|---|---|
| `memories::archive()` | `Err("USER_DB is not deployed…")` | `archive_history(before?)` plans the turns older than the cut-off (default 2 days), sends them, and drops them from the canister **only after USER_DB acknowledges**. `recall_history(needle, limit)` reads them back. |
| `safety_flush()` | `Err("ADMIN_DB is not deployed…")` | async: builds the outbox batch, calls `export_violation_from_kip`, and clears only what was acknowledged. |
| `skills::daily_check()` | a sentence saying SKILLS_DB is missing | `skills_sync()` asks `registry`, pushes up every skill the KIP carries that SKILLS_DB lacks, publishes the Gospel version, and caches the answer; `skills_check` (a query) and the skills intent show that cache. |

Every refusal path is still there for the unreachable case: a failed outcall leaves
the KIP's own copy untouched and answers with `USER_DB could not be reached (…) —
nothing was archived` / `ADMIN_DB refused the export (…) — N flag(s) are still held`
/ `SKILLS_DB could not be reached (…) — the local registry is unchanged`.
`set_db_ids` re-points the three ids without a rebuild; `db_ids` reads them.

## 13.3 Proof (call output, 2026-12-13)

Archive round trip, on a throwaway principal (`42b3v-…-mae`) so no real history moved:

```
archive_history (opt 9999999999999999999)
  Ok("4 turn(s) archived to USER_DB and 4 dropped from the canister; the reasoning
      traces and the digest stayed.")
recall_history ("", 10)        → the 4 archived turns, newest first
recall_history ("arch test", 10) → 1 hit
user-db stats()                → turns 4, principals 1, writer b"khojj-syaaa-…-cai"
```

Flag to ADMIN_DB (`safety_selftest` writes one record typed `selftest`, so the
audit log never confuses it with a real violation):

```
safety_selftest (principal "42b3v-…-mae")  → id 1
safety_flush                               → Ok(1)
admin-db get_flags (5, null)               → the record: principal 42b3v…, type
                                             "selftest", severity "soft"
admin-db analytics()                       → total_flags 1, by_type [selftest 1],
                                             distinct_principals_flagged 1
safety_export() afterwards                 → outbox empty (0 selftest rows)
```

Knowledge-graph backup:

```
kg_backup_push → Ok("knowledge-graph backup of 695 byte(s) (4 nodes, 1 edges)
                     stored in USER_DB")
user-db get_kg_backup() → blob "{\"format\":\"tia-kg-backup/1\", … 4 nodes …}"
```

Skills and Gospel:

```
skills_sync → Ok("SKILLS_DB checked at …: 15 skill(s) in the registry, 15 pushed up
                  from this KIP, published Gospel v5.0 as the first version.")
skills-db latest_gospel() → version "5.0", published_by khojj-syaaa-…-cai
skills-db registry()      → 15 entries
kip skills_check()        → "7 skill definition(s) loaded from skills/, 8 implemented
                             in the canister. SKILLS_DB checked at …: 15 skill(s)…"
```

Leaving the `selftest` row in ADMIN_DB is deliberate: it is the record that proves
the path, and it says what it is. `purge_before()` removes it with the retention
sweep.

---

# 14. The browser workstation: two kinds of tab

Brent, 2026-12-13: *"we can make a separate tab for those type of apps maybe…
since they are user accounts anyways"* and *"cool if user clicks on a javascript
app it goes to a different process."* So the browser has two surfaces and the app
chooses between them — the person never picks.

**READ tabs** — public pages. `read_page(url)` fetches through the HTTPS outcall,
then extracts the main content (article/main, else body; nav, header, footer,
aside, scripts, styles and forms dropped), the title, the links (text → absolute
href, 40) and the forms (action, method, fields with type/placeholder/required,
submit text). The tab renders that text, not a frame.

**APP tabs** — account surfaces (Gmail, Calendar, Drive, Outlook, X, Slack, Notion,
LinkedIn, Meta, Discord, Stripe, GitHub, Asana). A known host never even gets
fetched: the tab says which service it is, that it needs the account, and offers
Connect. With a token connected, Tia works it through the service's API. The token
is stored per principal in the user record (`Integration { service, enabled,
oauth_token, connected_at }`), never returned by `my_apps`, never logged; the
receipt names the service only.

**Routing rule** — a fetch that extracts to almost nothing *and* is machinery
(3+ scripts, a client-app root such as `id="root"`/`__next`, or a script tag with
fewer than ten words) is a shell, so the tab flips to APP by itself. The verdict is
remembered per host in the canister (`h:<host>` → `read` or `app:<service>`), so
the second visit to that host costs no fetch at all.

**Cycle discipline** — pages cache for ten minutes per URL, 24 pages max, and a
cached reply says so (`from_cache`, plus "this cost no cycles"). A reload or three
questions about one page cost nothing after the first fetch.

**Honest fallback** — when there is nothing readable (a genuinely unknown shell, a
redirect the canister cannot follow, or a host that refuses the request) the tab
says so in words and offers the real-tab button. Never a blank frame.

**Tia's control** — `[[open: url]]` / `[[tab: n]]` / `[[close: n]]` are parsed from
her reply and executed **only** when the tab is in TIA mode; in USER mode the page
never moves and the log says she wanted to. A UI command the turn produced
(`ui_command`, e.g. `open:browser:<url>`) is parked per caller by `send_message`
and taken once by the front end (`take_ui_command`), so `send_message`'s shape is
unchanged.

## 14.1 The limits, so nobody mistakes it for a browser

- **No JavaScript.** An outcall returns bytes; nothing on the page runs. A site
  that builds itself in the browser cannot be read — that is the APP tab or a real
  tab, and the tab says which.
- **No form submission.** Forms are inventoried, never submitted (the canister has
  no session with the site anyway).
- **400 KB cap, one response, no redirects followed.** The transform strips the
  Location header, so a 3xx answers "this address redirects somewhere else" rather
  than pretending to be a page.
- **Some hosts refuse the request.** Wikipedia and bbc.com answer the canister with
  `SysTransient` on 2026-12-13 while news.ycombinator.com, iana.org and
  example.com read fine. That is a host/CDN decision, not a bug, and it ends in the
  real-tab fallback.
- **No OAuth client yet.** An APP tab can store a token handed to it, but the
  consent flow needs a client id + secret that only Brent can create (Google Cloud,
  Microsoft Entra, X developer portal). The tab names exactly what is missing
  (`needs`), which is the seam to close next.

`backend/kip-wasm/src/modules/browser.rs` holds all of it (MemoryId 11: pages,
host verdicts, tab strips); `frontend/src/components/tabs/BrowserTab.jsx` is the
surface; `frontend/src/services/tia.js` is the app's only door to the canister.

---

# 15. Front end: what was deployed and why (2026-12-13)

The deployed bundle at `or2rw` was **not** a build of this repo. It was an earlier,
smaller app (`TIA 🎯`, a chat tab plus five "Coming Soon" placeholders, no browser
code at all), whose source is not in this repository. The repo's app is the larger
lineage: real login/signup, chat, files, software (the VST rack), settings, tokens,
scripture for admins, and a BrowserTab that still called dead CORS proxies.

So "add the browser tab" meant "make the repo app good enough to be the live app".
Three defects had to be fixed before deploying, all found on a **new staging
canister** (`yhx6a-qiaaa-aaaao-bbxwq-cai`), never on the live one:

1. **Sign-in went to localhost.** `AuthContext` chose the identity provider with
   `process.env.NODE_ENV === 'production'`; Vite does not define `process.env`, so
   the check was `undefined` and every login opened
   `http://localhost:4943?canisterId=…`. Now `import.meta.env.DEV` decides.
2. **Chat called a dead Flask bridge** (`VITE_BRIDGE_URL`, DigitalOcean). The chat
   tab and the browser tab now call `send_message` on the canister itself through
   `src/services/tia.js`.
3. **"Try Demo" could not enter.** It set `isAuthenticated` false, so
   `ProtectedRoute` bounced back to `/login`. It now enters as the canister's
   anonymous caller — Tia answers, pages can be read, nothing is written to an
   account.

Verified in a real browser on staging (Chrome 159 through `genteam-browser`): the
login page renders; demo entry reaches the app; every tab renders (Browser, Chat,
Files, Software/VST rack, Settings, Logout); chat answers from the canister
(`hey tia, who are you` → `Welcome back. What's the priority today? 💙`); the
browser tab reads news.ycombinator.com (690 words, 40 links, 1 form), iana.org
(117 words, 26 links), example.com (25 words), serves cached pages with the cache
line, and routes `mail.google.com` to a Gmail APP tab that says
*"To turn this on: Google OAuth client id + Gmail scope."*

The II popup sign-in itself could not be completed by automation (Chrome blocks the
`window.open` the auth client uses without a real user gesture), so that one path
is verified by inspection — same auth client, same provider as the live app — and
is the first thing to try by hand.

**Decision: deployed to `or2rw-3aaaa-aaaao-a4urq-cai`** and re-verified there
(login page, demo entry, chat from the canister, browser tab reading iana.org with
25 links). The previous bundle is preserved byte-for-byte in
`docs/legacy/live-bundle-2026-12-13/` (index.html + assets) so it can be restored by
deploying that folder as an asset canister if anything is wrong for Brent.

Staging stays up at `yhx6a-qiaaa-aaaao-bbxwq-cai.icp0.io` for the next change to be
tried before it touches the live app.

## 15.1 What is still not wired (unchanged by this work)

- The model call behind `chj4z` — Tia still answers from the Gospel and scripture
  and says so. Her tab commands therefore rarely fire today; the grammar and the
  `ui_command` hand-off are ready for the day the model lands.
- Voice input and voice output still point at the retired Flask bridge, so they
  fail quietly rather than working (`SoftwareTab`'s chat box is the same).
- OAuth clients for the APP tabs (see §14.1).
- Compiled skill wasm: SKILLS_DB distributes definitions; no skill is compiled yet.
