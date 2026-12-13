# QA pass — Software Center, Game Station, Settings, Files (2026-12-13, night)

Branch `gospel-scripture-canister`, deployed to production **or2rw-3aaaa-aaaao-a4urq-cai**
after staging **yhx6a-qiaaa-aaaao-bbxwq-cai**. KIP `khojj-syaaa-aaaao-a4uja-cai`
upgraded twice (endpoints, then the rack routing fix). 83 Rust tests, 14 engine
tests, and the browser checks below. Everything here was run, not assumed.

| | |
|---|---|
| KIP | `khojj-syaaa-aaaao-a4uja-cai`, upgraded in place (stable memory kept) |
| Front end | `index-CKvyD3rN.js` on or2rw, `index-DyjfT__I.js` on staging before it |
| Rust tests | 83 passing (`cargo test -p kip-wasm`) — was 61 |
| Engine tests | 14 passing (`cd frontend && npm test`) |
| Live calls | send_message / take_ui_command / vst_* / files_* / memory_* — outputs quoted below |

## 1. Music Studio (was: VST Rack mock)

**Tested.** Opened the tab, added each effect, moved it up/down, toggled it,
dragged parameters, saved and recalled a preset, loaded a synth, exported a WAV,
and sent Tia a rack command from her panel.

**Broken (all of it, honestly):**
- Start opened a mic analyser and never built the chain — the "effects" were React
  state only. Every effect node, the chain order, and the parameter mapping did not exist.
- Presets went to `localStorage` with `prompt()` and did nothing else; they were not
  per-user and did not survive a different browser.
- Audio File decoded a file but played it *past* the chain (`source → analyser → destination`).
- Export only re-downloaded MediaRecorder chunks, and nothing recorded them, so the
  button was always disabled.
- Synth buttons added a "synth" row to the effects chain — they never made a sound.
- `Start` was hard-blocked by the voice flag, so the whole rack was dead while voice is off.

**Fixed.**
- `frontend/src/lib/audioRack.js` builds a real graph: reverb (convolver with a
  generated impulse), delay (delay + feedback loop), distortion (waveshaper curve
  from drive), EQ (three biquads), compressor (`DynamicsCompressorNode`), filter
  (low-pass biquad). Bypassed nodes are skipped; parameters set live `AudioParam`s.
- Template picker ("What do you want to make today?"): loop, vocals, lo-fi, mastering-ish.
- Presets save to the canister and recall the full chain; a preset is `{name, chain}`.
- Audio File plays *through* the chain (`source → graph → analyser → destination`).
- Export renders the same chain in an `OfflineAudioContext` and downloads 16-bit PCM WAV.
- The four synths are real sources (`playSynth`): oscillator, FM, modular (LFO on the
  filter), bass — each playable through the chain.
- The rack is saved per principal in the WORKSTATIONS store (`vst_load` / `vst_save` /
  `vst_command`), validated and clamped in Rust (`normalize_chain`), defaults filled.
- Tia can change it by message: "add reverb 40%" → her reply + `take_ui_command` =
  `vst:add:reverb:40`, and the saved chain changes. Live call shown below.
- Microphone is still behind `VOICE_ENABLED`, and the tab says so.

**Evidence.**
- Offline render in headless Chrome (real WebAudio, 44.1 kHz):
  `dry rms=0.1644 peak=0.346` → `wet rms=0.2505 peak=0.669` through distortion →
  reverb → EQ → compressor → delay → filter; `built nodes 6` with the bypassed delay
  skipped; WAV `RIFF/WAVE … bytes 352844, ch 2, rate 44100, bits 16, size ok`;
  a reverb-only render's last sample is `0.1013` against the dry `0.0001`, i.e. the
  tail is really there.
- Live canister:
  `vst_save({"chain":[{"effect":"filter",…}]})` → `Ok = "{\"chain\":[…\"frequency\":4200.0,\"resonance\":1.0}],\"presets\":[],\"updated_at\":…}"`;
  `send_message("add reverb 40%")` → `"Reverb at 40% mix is in — chain is now Filter → Reverb. 💙"`,
  `take_ui_command` → `opt "vst:add:reverb:40"`, and `vst_load` then returns both nodes with `mix = 40.0`.

**Still mock on purpose:** Export Stems and Export MIDI — they need a multitrack
writer and a MIDI encoder, so the UI says that instead of faking a file. Loop/song
arrangement beyond a single chain is not built.

## 2. Game Station (new — the spec's workstation #10)

**Tested.** Started each Tia-led game from the Game Station and from chat, answered a
turn, asked a question it cannot answer, guessed correctly, and quit. Played a move
on both boards. Reloaded with a saved position.

**Built real.**
- Seven chat games in the KIP rule layer (`modules/games.rs`, MemoryId 13), no model
  call: 20 Questions (24-thing bank with an attribute table, negation, guesses, 20-question
  limit), Trivia (12-question bank, 5-round score, fact after each answer), Would You
  Rather (8 pairs, 5 rounds), Mad Libs (two stories, blanks filled in order and read
  back), Text Adventure (5 rooms, 6 exits, items, inventory, take, look), Story Collab
  (alternating lines), D&D Lite (class, three scenes, HP from a roll).
- Exit triggers `stop / done / quit / end game / stop playing / back to normal` end the
  game and say so; a game in progress owns the turn, so "yes" or "it's a dog" reaches
  the game rather than the greeter.
- Game mode: `take_ui_command` returns `game:<kind>` / `game:none`, and the Chat tab
  switches her bubble colour and shows a banner while a round is live.
- Chess: `frontend/src/lib/chessEngine.js` on **chess.js 1.4.0** — legality comes from
  its move list, so an illegal move is impossible; search is depth 1 (easy, picks from
  the top half), 2 (medium), 3 (hard) with alpha-beta and centre/piece evaluation.
- Checkers: `frontend/src/lib/checkers.js` — American rules: compulsory captures,
  maximal jump chains, kings in four directions, crowning, no-move loss guard.
- Both boards save the position to the canister (`game_save`/`game_load`) and count
  finished games (`game_record_result` → `game_stats`); Tia's lines come from
  `game_line` so the boards and the chat games speak with one voice.

**Evidence.**
- Live: `send_message("let us play 20 questions")` → game opened, `take_ui_command` →
  `opt "game:20q"`; `"is it alive?"` → `"Nope. (19 left)"`; `"stop"` →
  `"That was fun — done! What else can I help with? 💙"`, command `game:none`.
- `game_record_result("chess","win")` → `{"chess":1,"chess_wins":1}`.
- `npm test`: 14/14 — illegal chess move refused and position unchanged; Tia legal at
  all three levels over 12 plies each; hard finds a free queen (`Qxd4`); Fool's mate
  recognised as a win; checkers opening 12-vs-12 with 7 legal moves; men cannot move
  backwards and kings can; a capture is compulsory; a double jump is one move and must
  be taken; crowning works; a side with no pieces loses; Tia's capture found; save/restore round-trips.
- Deployed bundle (headless Chrome on or2rw): Software → Game Station → Chess rendered
  64 squares, e2 selected, e4 played, and her reply landed: "Okay. Your move — I'm watching 😏".
- Deployed bundle: Software Center shows 10 tiles, 5 ready (Music Studio, Notes, Tasks,
  Calendar, Game Station), 5 labelled "Needs work — …", no dead Play buttons.

**Still not built on purpose:** Doom/Commander Keen (js-dos + WAD licensing), A Dark
Room, and `.ink` stories — they need assets and runtimes that are not in this build, so
they are named here rather than offered as tiles. Chess uses our own search, not
Stockfish WASM (~150 KB gz): adding it would strengthen "hard", and the engine
interface is already a drop-in point.

## 3. Software Center (new shape)

The old tab was one mock rack; the spec has **ten workstations**. The tab is now a grid
served by the canister's `workstation_catalog`, so the grid and Tia agree:

| # | Workstation | id | State |
|---|---|---|---|
| 1 | Music Studio | `music_studio` | working (above) |
| 2 | Excel | `excel` | needs a spreadsheet engine |
| 3 | PDF Tools | `pdf` | needs a PDF library + file shelf |
| 4 | Image Editor | `image` | needs an editor surface (generative side needs the image capability) |
| 5 | Vector Generator | `vector` | not built |
| 6 | Notes | `notes` | working — canister-backed |
| 7 | Drawing | `drawing` | not built |
| 8 | Task Manager | `tasks` | working — the events module's reminders |
| 9 | Calendar | `calendar` | working — the events module's events |
| 10 | Game Station | `games` | working (above) |

**Workstation ids reconciled.** `modules/workstations.rs` carried the scaffold's 15
ids; it now carries these ten plus the app's own six surfaces (`browser`, `chat`,
`files`, `settings`, `research`, `storage`) marked `section = "app"`. Old ids still
resolve through `from_id` aliases — `vst_rack`/`vst`/`audio` → `music_studio`,
`todo` → `tasks`, `code`/`text` → `notes`, `video_editor` → `browser` — so a saved open
state or an old "open the vst rack" still lands. Dropped: `VideoEditor` (the spec puts
video in the Browser page), and `AudioEditor`/`TextEditor`/`CodeEditor` merged into
Music Studio/Notes.

## 4. Settings — the three sections that were unverified

**Integrations.** Was three static cards with dead buttons. Now: the real app table
(`my_apps`) with connected state and the exact thing each needs, a token field per
service that calls `connect_app`, and Disconnect. Verified by reading `my_apps` through
the deployed bundle's own service layer; OAuth client ids are still missing, and the
page says so rather than pretending.

**Local Access.** "Add Folder" did nothing. Now it opens the File System Access picker,
stores the handle in IndexedDB, lists granted folders and can remove them; the grant
never leaves the browser, and "Add Program" is replaced by a plain sentence that a web
app cannot launch programs here (no fake button).

**Tia Memory.** Was hardcoded "127 memories / 2.4 MB" for every account, with two dead
buttons. Now: real numbers from `memory_stats` (turns/cap, characters, digest lines,
promotion candidates), "View All Memories" loads the live turns + digest + proposals,
and "Clear All Memories" calls `clear_memories` (short-term context only — the USER_DB
archive is untouched, and the page says so). Live: `memory_stats` returned
`turns = 20, characters = 692, digest_lines = 8, proposals = 0, short_term_cap = 20`.

## 5. Files — an upload end to end, and where the bytes go

**Before:** the upload handler was `console.log(uploadedFiles)`; the list was permanently empty.

**Now:** bytes go into the KIP's **own stable memory** (MemoryId 12, `modules/files.rs`),
keyed by principal. One upload is capped at 2 MB (the IC's ingress limit), 8 MB per
account; the page shows usage, and a download is a `query` (no cycles). Delete removes
both the blob and its metadata.

**Evidence (live):** `upload_file("qa-note.txt","text/plain", blob "hello from the canister")`
→ `Ok = {id = "f0001", bytes = 23, stored_in = "this canister's stable memory"}`;
`files_list` → one file, `bytes_used = 23`, `bytes_limit = 8_000_000`;
`read_file("f0001")` → `opt blob "hello from the canister"`; then deleted
(`delete_file` → `Ok`).

## 6. What else broke while in there

- `add reverb 40%` never reached the rack: `workstation_command` only accepted
  "open/launch/start" verbs, so the command fell through to the model fallback. Fixed
  with a rack-command rule in `orchestrator::classify` (test:
  `a_rack_command_routes_without_an_open_verb`), and the handler now applies the change
  before answering, so the reply and the saved chain cannot disagree.
- The rack command's `Draft.source` was `&'static str`; the command now travels through
  `take_ui_command` instead of being smuggled in the trace string.
- The software catalog's `WorkstationInfo` grew `section`/`status`/`note`, so the grid
  cannot claim a surface works when the canister says it does not.

## 7. Assumptions and open items

- The chat games' state is per **principal**, not per front-end conversation: the
  canister has no conversation id, and this keeps "a 20 Questions round survives a
  reload" true. Two tabs play the same round.
- Chess strength: "hard" is depth 3 with a hand-written evaluation — fine for a human
  beginner, not a 1500 player. Stockfish WASM is the next step.
- `.wav` export is 16-bit stereo at the source's sample rate; no resampling options yet.
- The Music Studio's Templates are chains, not songs: no arrangement view.
- `npm test` is a new script (`node --test tests/`); it runs without a browser because
  the engines are pure. The audio engine check needs Chrome and lives in this doc as a
  transcript, not a committed test.
