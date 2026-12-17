# QA pass — Software Center, Game Station, Settings, Files (2026-12-13, night)

## Deploy + #17 re-smoke (2026-12-17 evening)

kip upgraded + candid MetaEntry; staging FE `index-DereZY2Z.js` (prod still
`index-BVplXSt9.js`). Re-smoke: trap → `beat:reload` + pending trap@140; reverb
`vst:add:reverb:40`; load Nova `vst:add:eq`; Nova high `vst:set:eq:high:6`;
Pancake threshold `vst:set:compressor:threshold:-18`; surface meta “where am I”
with music_studio → Music Studio. No production FE. PR #28 candid/surface fix.

## Spark #17 live smoke (2026-12-17)

Earlier pre-deploy smoke: trap parked but take was `open:music_studio`; knobs/
named loads scripture-only; candid still Empty. Superseded by evening deploy pass.

## Software Center — open-command leaks (2026-12-17)

Open spreadsheet / image editor (and other not-ready tiles) no longer re-park the
previous `take_ui_command` or leave Music Studio stuck open. Gated opens refuse
in `open_for`, park `open:software:`, and the Software Center clear/replaces to
the grid. Unit tests cover `take_command_for` + `honourSoftwareOpen`. No deploy.

## Music Studio — drum voice knobs (2026-12-17)

Kit tracks expose volume / tune / decay / tone / drive under the selected row;
edits persist with `vst_save` song. Canister surface-meta upgrade is documented
in `docs/CANISTER_UPGRADE_SURFACE_META.md` — not deployed from this pass.


Branch `gospel-scripture-canister`, deployed to production **or2rw-3aaaa-aaaao-a4urq-cai**
after staging **yhx6a-qiaaa-aaaao-bbxwq-cai**. KIP `khojj-syaaa-aaaao-a4uja-cai`
upgraded four times (endpoints, the rack routing fix, the 20 Questions rebuild, then the
naming/learning pass).
111 Rust tests, 14 engine tests, and the browser checks below. Everything here was run,
not assumed. The 20 Questions pass at the end of §2 was verified in a real browser at
both URLs.

| | |
|---|---|
| KIP | `khojj-syaaa-aaaao-a4uja-cai`, upgraded in place (stable memory kept) |
| Front end | `index-CKvyD3rN.js` on or2rw, `index-DyjfT__I.js` on staging before it |
| Rust tests | 111 passing (`cargo test -p kip-wasm`) — was 94, then 83, then 61 |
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

**Fixed 2026-12-13 (night, fifth pass): after a loss she asks for the name, and losing
is allowed.**

Brent played the deployed game and found two things the round did not cover, and then
called off the win-rate chase: *"it's for fun.. she doesn't always have to get it."*

- **The answer to "What was it?" was thrown away.** After a loss she asked, and then
  treated the reply as another yes/no — "yes" got "Then I don't know it", and the round
  was gone. There is a real naming sub-state now: the next message is read as the thing,
  stored in that player's book with the tag set the round's answers gave it, and confirmed
  in her voice. A bare **yes / no / maybe** at that prompt is refused with a plain
  "Just the name — what was it?" and the prompt is kept; "never mind" / "skip" ends it
  politely.
- **Losing is a feature.** A round that runs out or contradicts itself ends with a
  good-natured loss — the thing is named, the player is congratulated, and a rematch is
  offered — instead of a failure message. The `Give-up` path (eight answers and her best
  candidate still more contradicted than confirmed) and the twentieth question both land
  there.
- **The bank is fifty things, chosen for range** — animals, people, plants, food, the
  house, tools, clothes, vehicles, weather — not a hundred for the sake of a win target.
  Common objects are reachable in five to eight questions, and a thing outside the book
  is a fair loss rather than an edge case.
- **Candidates are ranked, not filtered**: the live set is everything within a band of the
  best score, so one contradictory answer no longer empties the game. The best thing stays
  in play and the round ends on a real guess or at twenty.
- **The learning loop closes**: a named thing is remembered (`20q:book:<principal>`, capped
  at 40 names, 64 chars each) with its tags, and gets the same pick head-start a win does,
  so the next round finds it — in the transcript below, three questions after a twenty-
  question loss.

**Fixed 2026-12-13 (night, second pass): 20 Questions was inverted, and four other
openings promised more than their handlers did.**

- **20 Questions could not be played at all.** The opener said "Think of something and
  I'll guess it"; the handler was built for the opposite game — the player asking, Tia
  answering by attribute — so answering "yes" got "I only take yes/no on this side…".
  Rebuilt so she guesses: she holds the 24-thing bank, asks the question that splits it
  closest to half, accepts yes / no / maybe / sort of / I don't know, and guesses when one
  candidate is left, when the leader is far enough ahead, or at the twentieth. Two ideas
  are taken from Burgener's 20Q algorithm as it appears in `chrisspen/asklet` (read for
  the ideas, nothing ported): **ranked guessing** (every thing carries a score, each
  answer re-weights it, the leader is guessed early) and **learning across rounds**
  (attribute weights and a remembered pick are persisted per user in stable memory,
  clamped and capped, so state cannot grow with the number of games).
- **Mad Libs dropped two of the five words** — the pages had three blank slots for five
  parts. The two pages now have exactly one blank per part, and a test checks that count.
- **Would You Rather never heard the answer** — its reaction was random and its "first
  or second" guess matched on any shared word ("I'd have to say the second" counted as
  the first), so the choice it acknowledged was not the choice you made. It now reads
  the pick, says it back, and reacts to it; an answer it cannot read gets one question
  back instead of a wrong echo.
- **Story Collab ignored your line** and wrote blind, which made "collab" a monologue.
  Her turn now quotes the line you wrote and answers it.
- **D&D Lite printed the raw clock value** in its defeat line ("The 1623-rolls will do
  that") instead of the d20 it rolled; fixed.
- **Exit at any point** now covers `stop / quit / done / back to normal / end game /
  stop the game / i'm done / i quit / that's enough` and filler around them ("i want to
  stop"), while a sentence with content still belongs to the brain ("stop the deploy").
  A finished round keeps just enough state to restart on "play again" and no longer
  shows as a game in progress.
- **The Game Station's "Play here" panel closed itself.** Every click inside the panel
  bubbled to the card's toggle, so pressing "Play here" (or Send or ✕) collapsed the
  game it had just opened — the in-tab entry point could not be used at all. The card
  owns the toggle now, the panel stops the bubbling and has its own ✕. Verified in the
  browser at `yhx6a` and `or2rw`: Play here → her opener and question 1 → an answer →
  question 2, panel still open; ✕ closes it back to the card.
- **Asking for another game by name mid-round switches to it** — "quiz me" during 20
  Questions used to be read as a bad yes/no answer. Named starts, a restart and the
  exits are checked before a game turn is dispatched, so no round traps you.

**Built real.**
- Seven chat games in the KIP rule layer (`modules/games.rs`, MemoryId 13), no model
  call: 20 Questions (Tia guesses against a 24-thing tagged bank, ranked scores and a
  learning step, 20-question cap), Trivia (12-question bank, 5-round score, fact after
  each answer), Would You Rather (8 pairs, 5 rounds), Mad Libs (two stories, one blank
  per word and every word on the page), Text Adventure (5 rooms, 6 exits, items,
  inventory, take, look), Story Collab (she answers the line you wrote), D&D Lite
  (class, three scenes, HP from a roll).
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
- **A whole round in the live app** (headless Chrome, `or2rw`, demo sign-in, 2026-12-13
  evening). Thinking of a pizza:

  ```
  YOU: let's play 20 questions
  TIA: Ooh, I love this one. 🎮 Think of something — an animal, an object, a food,
       anything ordinary — and don't tell me. I ask, you answer yes or no, twenty
       questions, and I guess it. Say "stop" any time.
       Would you find it outdoors? (1 of 20)
  YOU: no
  TIA: Nope. Do you see one most days? (2 of 20)
  YOU: yes
  TIA: Yes. Is it man-made? (3 of 20)
  YOU: no
  TIA: Nope. Can you hold it in one hand? (4 of 20)
  YOU: no
  TIA: Nope. Is it alive? (5 of 20)
  YOU: no
  TIA: Nope. Is it a pizza? (6 of 20)
  YOU: yes
  TIA: It's a pizza! 😏 6 of twenty — you made me work for that one. Again? 💙
  ```

  Then the same player, same secret, a second round: `play again` → three questions →
  `Is it a pizza? (4 of 20)` → won on 4. Learning is visible from the chat, not only in
  a test. On production a different secret (a bicycle) went: outdoors yes → alive no →
  man-made yes → most days yes → `Is it a bicycle? (5 of 20)` → won. The chat's
  "Game in progress" banner appears while a round is live and clears when it ends.
- `send_message("let us play 20 questions")` → game opened, `take_ui_command` →
  `opt "game:20q"`; `"stop"` mid-round →
  `"That was fun — done! What else can I help with? 💙"`, command `game:none`.
- `game_record_result("chess","win")` → `{"chess":1,"chess_wins":1}`.
- **A lost round, then a won one, on production** (`or2rw`, deployed KIP, a fresh user):

  ```
  YOU: let's play 20 questions
  TIA: [opener] Would you find it outdoors? (1 of 20)
  YOU: no
  … eighteen questions, answered honestly about a xylophone …
  TIA: Hm. Not a pillow.
  TIA: Twenty questions and I never got there, so that's your win — well played. 🙌
       What was it? I want it in the book.
  YOU: xylophone
  TIA: a xylophone. Good one — you win that round, no argument. It goes in the book with
       what you just told me about it, so rematch and I'll know it. 💙
  YOU: play again
  TIA: [opener] Would you find it outdoors? (1 of 20)
  YOU: no
  TIA: Nope. Is it man-made? (2 of 20)
  YOU: yes
  TIA: Yes. Is it a xylophone? (3 of 20)
  YOU: yes
  TIA: It's a xylophone! 😏 3 of twenty — you made me work for that one. Again? 💙
  ```

  And the naming prompt refusing an answer that is not a name, on production:
  `"yes"` → `"Just the name — what was it? 💙"`, `"no"` → the same, `"a glockenspiel"` →
  `"a glockenspiel. Good one — you win that round, no argument. It goes in the book, so
  rematch and I'll know it. 💙"`.
- The same loss line was also played to in the browser (`or2rw`, demo sign-in) before the
  naming checks: twenty questions, `"Is it a bicycle? (20 of 20)"` refused, then
  `"Twenty questions and I never got there, so that's your win — well played. 🙌 What was
  it? I want it in the book."`
- `cargo test -p kip-wasm`: 111/111. The games ones, by name:
  `twenty_questions_guesses_a_thing_in_twenty` (six secrets, answered honestly, a win
  inside the twenty each time), `a_second_round_on_the_same_thing_takes_fewer_questions`
  (five secrets, second round strictly shorter), `a_loss_asks_what_it_was_and_learns_from_the_reveal`,
  `twenty_questions_asks_one_question_and_narrows`, `twenty_questions_hears_maybe_and_does_not_throw_the_field_away`,
  `twenty_questions_asks_again_instead_of_burning_a_question`,
  `twenty_questions_takes_a_wrong_guess_and_keeps_going`,
  `every_chat_game_quits_on_any_exit_word_at_any_point` (7 games × 6 exit phrasings, each
  started and one turn in), `trivia_plays_five_questions_to_a_score`,
  `mad_libs_completes_a_round_with_every_word_on_the_page`, `every_mad_lib_has_one_blank_per_part`,
  `a_normal_sentence_with_stop_in_it_is_not_an_exit`,
  `asking_for_another_game_mid_round_switches_to_it`,
  `would_you_rather_hears_which_side_was_chosen`,
  `a_finished_round_plays_again_and_stops_being_in_progress`,
  `the_bank_is_wide_and_every_tag_is_real` (40–60 things, no duplicate names, every tag
  real, every question reachable), `a_common_thing_is_guessed_well_inside_the_twenty`
  (eighteen things), `a_loss_asks_for_the_name_and_the_name_is_not_yes_or_no`,
  `a_named_thing_is_learned_and_guessed_next_round`, `naming_an_old_thing_learns_instead_of_adding_it_again`,
  `naming_skips_when_they_do_not_know_either`, `a_lost_round_ends_asking_what_it_was`.
- `npm test`: 14/14 — illegal chess move refused and position unchanged; Tia legal at
  all three levels over 12 plies each; hard finds a free queen (`Qxd4`); Fool's mate
  recognised as a win; checkers opening 12-vs-12 with 7 legal moves; men cannot move
  backwards and kings can; a capture is compulsory; a double jump is one move and must
  be taken; crowning works; a side with no pieces loses; Tia's capture found; save/restore round-trips.
  (The script said `node --test tests/`, which does not resolve on Node 22 — fixed to
  `node --test tests/*.test.mjs` so the suite is runnable on this machine again.)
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

## 2026-12-14 — sign-in, admin, browser commands and Gospel answers

Rust 118 tests, front-end 34. Backend `khojj` and both front ends (`or2rw`, `yhx6a`) deployed; every
item below was clicked through in a browser on staging **and** production, or read back from the live
canister.

- **Sign-in creates the user.** `create_user` was reachable only from the Signup page, so an II
  sign-in created nothing (count 0, guest mode everywhere, anchors with no owner). `UserContext` now
  creates the record on a first II sign-in; demo writes nothing. Verified at the canister that the
  count stays 0 until a real sign-in.
- **Admin is Brent's principal.** `is_admin(zc4vp-…)` returns true on the live canister and
  `admin_count` = 2 (owner + deploy identity); before, only the installer was admin.
- **Browser chat obeys his phrasing.** "I switch control to you.. Can you go to wikipedia.org" flips
  the tab to TIA and loads Wikipedia; the parser is `frontend/src/lib/pageCommands.js` with tests.
- **The Gospel answers.** "can you read gospel of Zo as well?" and "read it and learn from it" get
  real answers; "what does the gospel say about professionalism" quotes the one line that covers it;
  "what are your rules" no longer answers "who are you".
