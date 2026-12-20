# Test matrix — the functions Brent uses, one row each

One row per thing that can break for the one user this product is built for: Brent. Every row has an
id so a result can be recorded against it. A build is not handed to Brent with any row blank or
`never tried` unless the row names what blocks it (`STANDARD.md` §B5, §B15). Results go in
`docs/test-runs/<date>.md` using these ids: pass / fail / never tried, one line of evidence each.

**How each row is run:** by an agent (Spark), against the live canisters or the live front ends —
staging `yhx6a-qiaaa-aaaao-bbxwq-cai.icp0.io`, production
`or2rw-3aaaa-aaaao-a4urq-cai.icp0.io`, backend `khojj-syaaa-aaaao-a4uja-cai` — in a real browser
where the row is a screen, and as a canister call where the row is an answer. Brent is never the
runner. Rows marked **Brent's hand** are the ones only he can do (his Internet Identity passkey, an
OAuth client, a decision); they are named, never counted as passes.

Ids: `A` account · `C` chat · `M` memory · `B` browser tab · `F` files · `S` Software Center ·
`G` games · `T` settings · `P` gospel + scripture · `R` brain seam · `N` canisters and relays.

## A — Sign-in and account

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| A-01 | The login page opens at `/login` | three controls: Login with Internet Identity, Try Demo, Sign up | browser snapshot of `/login` |
| A-02 | **Brent's hand**: sign in with Internet Identity | Internet Identity returns to `/app`, header shows the Admin crown, principal is `zc4vp-…-6qe` | browser snapshot after his sign-in; `get_user` for his principal |
| A-03 | A first sign-in creates the account record | `get_user` returns a record after the first sign-in (`get_user_count` 0 → 1) | canister call `get_user` / `get_user_count` |
| A-04 | "Try Demo" enters the app as the anonymous caller | the app opens, Chat answers, nothing is written to any account | browser snapshot; `get_user_count` unchanged |
| A-05 | Sign out returns to `/login` and clears the session | the app shell is gone; reload lands on `/login` | browser click through |
| A-06 | Admin-only surfaces: the Scripture tab shows for admin, not for others | admin header shows "Admin" and the Scripture tab; demo has no Scripture tab | browser snapshot both ways; `is_admin` call |
| A-07 | The admin flag comes from the canister and the owner principal | `is_admin(zc4vp-…)` is true; `admin_count` is 2 | canister call `is_admin`, `admin_count` |

## C — Chat and answers

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| C-01 | Send a message; Tia answers in the chat | one user line, one Tia line with her voice, no error | browser snapshot after Enter; `send_message` reply |
| C-02 | "what can you do" answers as Tia | the three layers and the four screens, in her voice, no dump of a file | canister call `send_message` |
| C-03 | An open question gets a model answer | a real answer from the configured model (not "not wired yet") | `send_message` reply + `brain_status` calls counter up |
| C-04 | The conversation is kept for the account | `get_history` returns the turns oldest-first after a reload | canister call `get_history` (signed-in account) |
| C-05 | New conversation / conversation list | "Chats" and "New" appear once there is a conversation; New clears the thread | browser snapshot |
| C-06 | A chat command moves the real tab | "open the game station" → reply + `open:games:…` command, the Software tab opens Game Station | `send_message` + `take_ui_command`; browser |
| C-07 | The Music Studio rack obeys chat | "add reverb 40%" → `vst:add:reverb:40`, saved chain holds a reverb at 40% mix | `send_message`, `take_ui_command`, `vst_load` |
| C-08 | A beat sentence produces a beat | "make a lo-fi beat" → one reply naming the genre and tempo; `beat_pending` holds the patch | `send_message`, `beat_pending` |
| C-09 | A pending game owns the next message until quit | after "let's play 20 questions" the next message is answered as a game answer; "quit" ends it cleanly | `send_message` sequence, `game_in_progress` |

## M — Memory across turns

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| M-01 | "remember that my favourite colour is blue" stores a fact | reply says it was kept and names the fact; `kg_search` finds it | `send_message`, `kg_search`, `memory_stats` |
| M-02 | Asking a remembered fact back answers from the graph | "what is my favourite colour?" / "what's my favourite colour" answers "blue" from the knowledge graph, quoting no unrelated scripture | `send_message` on both phrasings (must not write a new fact) |
| M-03 | Short-term context carries 20 turns | `memory_stats` shows turns up to the 20-turn cap and a digest once turns fall off | canister call `memory_stats` |
| M-04 | Settings → 8 Tia Memory shows the real counts | turn count and digest lines from the canister, no "Reading…" stuck, View All and Clear All act | browser + canister `memory_stats` / `memory_detail` |
| M-05 | Clearing memory leaves the archive alone | Clear all → `memory_stats` turns 0; no error; `clear_memories` reported count | canister call `clear_memories` (test account only) |

## B — Browser tab

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| B-01 | The tab opens with a page rendered in the relay frame | Wikipedia renders inside the frame, "Open in a real tab" above it, cache line present | browser snapshot (iframe host `tia-browser-proxy.tia-relay.workers.dev`) |
| B-02 | Address + Go loads a page | typing `example.com` and Go shows Example Domain in the frame | browser snapshot |
| B-03 | "Ask Tia about this page" uses the page text | the reply answers from the page, not from the cover page or a miss | browser send on the Wikipedia page; `send_message` trace `intelligence` context includes page text |
| B-04 | "Open in a real tab" opens outside the app | a new browser tab opens the same URL | browser click + tabs list |
| B-05 | The cache line reports real numbers | "N page(s) cached · M served · K fetched" from `browser_cache_stats` | canister call `browser_cache_stats` |
| B-06 | A site that refuses the relay says so | a refusal renders as a sentence with "Open in a real tab", not a blank frame | browser visit to a blocking host |
| B-07 | APP tabs (Gmail, X, Slack) connect | **Brent's hand** (OAuth client ids) — not built until he supplies them | issue #7; `my_apps` rows say "needs OAuth" |

## F — Files

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| F-01 | The Files tab lists the account's files and usage | the list and "0 B / 7.63 MB" from `files_list` | browser snapshot; `files_list` call |
| F-02 | Upload a file | a row appears with name, size, and where the bytes are; `bytes_used` increases | browser (signed-in) or `upload_file` call; `files_list` |
| F-03 | Download gives the same bytes back | the bytes equal what was uploaded | `read_stored_file` call (`f0001` → "hello matrix") |
| F-04 | Delete removes the file | row gone; `files_list` shrinks; delete again returns "no file with that id" | `delete_file` + `files_list` |
| F-05 | A file over 2 MB is refused with its size | a sentence naming the cap, nothing uploaded | `upload_file` with > 2,000,000 bytes |
| F-06 | Signed-out upload is refused | "Sign in before uploading a file."; nothing stored | `upload_file` as anonymous / demo browser |

## S — Software Center

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| S-01 | The grid lists ten workstations from the canister | five ready (Music Studio, Notes, Task Manager, Calendar, Game Station), five locked with a reason | browser snapshot; `workstation_catalog` |
| S-02 | Music Studio opens | kits row, 16-step grid, "Play beat", "Export beat WAV", mixer chains | browser snapshot |
| S-03 | Music Studio rack: add effect, move, bypass, preset save/recall, WAV export | a real WebAudio chain, a preset that recalls, a downloadable WAV | node tests `beatLab.test.mjs`; browser rack click-through; QA_STATUS §1 |
| S-04 | Notes: create, list, reload, delete | the note survives a reload; `notes_list` returns it | `note_save` / `notes_list` (signed-in); browser (signed-in) |
| S-05 | Task Manager: add, complete, cancel | adding a task succeeds and it appears in `my_reminders` | `create_reminder(..., "once")` works; the UI's own call must use an accepted recurrence |
| S-06 | Calendar: add an event, list it | `my_events` returns the event; the surface shows it by day | `create_event` / `my_events` (signed-in) |
| S-07 | Locked tiles cannot be opened and say what they need | each disabled tile names the missing engine; clicking does nothing | browser snapshot |
| S-08 | Game Station opens | Chess, Checkers, and the seven chat games are listed with their trigger phrases | browser snapshot |
| S-09 | Chess: legal moves only, a move plays, Tia replies | e2–e4 plays, Tia answers with a legal move, an illegal click is refused | browser move + snapshot; `game_load` |
| S-10 | Checkers: compulsory captures and kings | a board opens and a move plays | browser; `game_load` |
| S-11 | A locked surface asked for in chat is refused honestly | "open Excel" says what it needs, does not pretend to open it | `send_message` |

## G — Games (Game Station, playable from chat)

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| G-01 | 20 Questions: opener, yes/no questions, guesses, quit | first question arrives; `game_in_progress` shows `20q`; quit ends it | `send_message` sequence, `game_in_progress` |
| G-02 | Trivia ("quiz me") | a question, five rounds, a score | `send_message` |
| G-03 | Would You Rather | an impossible choice, five rounds | `send_message` |
| G-04 | Mad Libs | five parts asked, the mess read back | `send_message` |
| G-05 | Text Adventure | rooms and exits; a move is answered | `send_message` |
| G-06 | Story Collab | alternating lines | `send_message` |
| G-07 | D&D Lite | a class, three scenes, a roll | `send_message` |
| G-08 | Game mode colour + surface | the game `ui_command` fires (`game:<kind>`) and Game Station opens | `take_ui_command`; browser |

## T — Settings (ten sections)

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| T-01 | Settings opens with ten sections | 1 Profile … 10 Brain | browser snapshot |
| T-02 | 1 Profile: principal, Copy, name/email/timezone/use case, Save | signed-in principal shown and copyable; Save Changes persists to `get_user` | browser + `get_user` / `update_profile` |
| T-03 | 2 Buy Tia renders the token packages | three packages with prices; payments are out of scope for one user (not exercised) | browser snapshot |
| T-04 | 3 Tia OS shows the real Gospel version and anchor count | the live number (`get_gospel_version`, anchor count), not a fixed mock | browser + `get_gospel_version` |
| T-05 | 4 Skills: the registry comes from the canister and toggling sticks | 15 skills listed; toggle → `get_enabled_skills` changes | browser + `skills_registry`, `enable_skill` |
| T-06 | 5 Capabilities: voice is off with a note, controls disabled | the amber note and the disabled toggles | browser snapshot (VOICE_ENABLED=false) |
| T-07 | 6 Integrations: rows are live; connect/disconnect | three services with what each needs; a token connect would store it | browser + `my_apps` |
| T-08 | 7 Local Access: honest, browser-only folders | "nothing is uploaded"; add/remove a folder row; Program Access says not available | browser |
| T-09 | 8 Tia Memory: real counts, View All, Clear | see M-04 / M-05 | browser + `memory_stats` |
| T-10 | 9 Account: the two buttons do something or are not shown | Export and Delete either work or say they are not built — no dead buttons | browser + code |
| T-11 | 10 Brain: status visible to anyone, form to admin, Save and Clear | status shows provider/model/cap/tokens; admin saves a provider and the seam answers; Clear removes the key | browser (signed-in) + `brain_status` / `set_brain_config` |

## P — Gospel and scripture

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| P-01 | The three Gospel texts and the version are served | `get_gospel`, `get_zo_gospel`, `get_gospel_version` return the compiled text and the repo's version | canister calls; lengths match `backend/kip-wasm/gospel/` |
| P-02 | "Read Gospel of Zo" answers in her voice, quotes, does not dump the file | a reply that quotes the communication line, not the file | `send_message` |
| P-03 | A rule question quotes the line it is about | "what are your rules" → the relevant rule quoted, not "who are you" | `send_message` |
| P-04 | "what are you" / "who are you" answers as Tia | the three layers, no file dump | `send_message` |
| P-05 | A correction is kept as a scripture anchor | a correction ("no, I meant …") stores an anchor with the next id | `send_message` + `list_anchors` |
| P-06 | "promote #N" freezes an anchor (admin) | the anchor's status becomes promoted and its id is unchanged | `send_message` / `promote_anchor` |
| P-07 | Anchors can be listed, read, added, deleted by the admin | `list_anchors`, `get_anchor`, `add_anchor`, `delete_anchor` round-trip | canister calls (add → get → delete) |
| P-08 | The Scripture tab is real: anchors listed, Gospel viewable, promote/delete work | the tab shows the live anchors and version; no hard-coded rows or dead buttons | browser (admin) + code |
| P-09 | Test noise is not quoted back | no reply begins "From scripture #N" for a QA/test anchor | `send_message` probes ("open the game station", "hi Tia", …) |

## R — Brain seam

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| R-01 | The seam is configured and visible | `brain_status` shows provider, model, key set, cap 50,000, seam `outcall` | canister call `brain_status` |
| R-02 | A model answer comes back through the relay | a real answer; calls/tokens counters rise | `send_message` + `brain_status` |
| R-03 | The daily cap is enforced | a lowered cap falls back to the honest `model_pending` line, no error | verified 2026-12-20 in task #24 (cap 100 → fallback) |
| R-04 | No key or a failed call falls back honestly | the rule layer's own line, never a stack trace or "error" | `brain_status` + `send_message` with a failed provider |
| R-05 | The model is grounded only in context | the prompt carries Gospel, scripture, memory, facts, skills, page text under the 12k budget | `route_preview` sections/sizes |

## N — Canisters and relays the app talks to

| id | Check | Pass looks like | Evidence that proves it |
|----|-------|-----------------|-------------------------|
| N-01 | Production front end `or2rw-3aaaa-aaaao-a4urq-cai` | serves the current build (bundle hash matches the branch build) | HTTP index.html fetch + bundle hash |
| N-02 | Staging front end `yhx6a-qiaaa-aaaao-bbxwq-cai` | serves the current build | HTTP index.html fetch + bundle hash |
| N-03 | KIP `khojj-syaaa-aaaao-a4uja-cai` | answers; `module_status` all wired; version current | canister call `module_status` |
| N-04 | `user-db` `ysqpn-raaaa-aaaao-bbxva-cai` | reachable; archive round-trip stores a turn | `archive_history` / `db_ids` |
| N-05 | `admin-db` `yvrjz-4yaaa-aaaao-bbxvq-cai` (also serves skills + Gospel versions) | reachable; `skills_sync` succeeds | `skills_check`, `skills_sync` |
| N-06 | `file-storage` `2pnbf-ciaaa-aaaao-bbx2q-cai` | upload, read and delete round-trip through it | F-02..F-04 |
| N-07 | `api-proxy` `2gokz-uaaaa-aaaao-bbx3a-cai` | `proxy_status` names it; ordinary chat does not use it | `proxy_status` |
| N-08 | Browser relay `tia-browser-proxy.tia-relay.workers.dev` | `/health` is `ok`; a page fetch returns with the key | HTTP checks; B-01 |
| N-09 | Brain relay `ty-relay.tia-relay.workers.dev` | answers a completion (through the canister outcall) | R-01, R-02 |
| N-10 | `db_ids` point at the deployed canisters | the five ids match `canister_ids.json` (skills_db is admin-db by design) | `db_ids` |
| N-11 | Cycles | KIP has a healthy cycle balance | `dfx canister status khojj` |

## Rows that are not Brent's to use

These are in the product but not on the one-user path; they are recorded so a green matrix is not
mistaken for a consumer-ready product.

| id | What | State |
|----|------|-------|
| X-01 | Signup page (`/signup`) | present, not a Brent function |
| X-02 | Buy Tia payments (Stripe / ICP) | out of scope for one user; not exercised |
| X-03 | Voice input/output | off on purpose (`VOICE_ENABLED=false`), issue #9 |
| X-04 | APP tabs OAuth | needs Brent's OAuth clients, issue #7 |
| X-05 | Locked Software Center tiles (Excel, PDF Tools, Image Editor, Vector Generator, Drawing) | say what they need; not built |
| X-06 | Game Station DOS/ink shelf | needs assets and a licence call, issue #5 |
