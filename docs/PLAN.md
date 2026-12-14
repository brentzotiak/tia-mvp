# Tia build plan — the one page that says what is done, what is next and who must do it

This exists because the grind outran the map. Scope kept arriving mid-build (games while the VST rack
was open, workstations while the browser was open) and the only place it all lived was a chat log and
my notes. So: one file, updated as work lands, and the specs stay the spec.

**The thesis, so the plan cannot drift from it** (Brent, 2026-12-13): *"she's just fun and cute but
super helpful and unique is the goal"* — games are a shelf in her house, not the house. Games get polish,
not gold-plating; the depth goes into memory (anchors, people, facts, reminders) and into the work she
takes off his plate. A game that loses with grace and remembers you beats one that always wins.

**The rules it encodes**
1. One workstream in flight at a time, per area. A new idea goes into this file before it goes into the build.
2. Staging canister first, production second, always.
3. No dead tiles. A surface either works or says what it needs.
4. Every hand-back carries evidence: a call output, a test name, a file that downloads.
5. Anything only Brent can do sits in "Needs Brent" and does not block other work.

---

## Where it stands (2026-12-14)

**Every known bug and limit, with repro, is in [`docs/BUGS.md`](BUGS.md). Start there** — this page
is the order of work, that page is the truth about what is broken.

| Thing | State |
|---|---|
| KIP canister `khojj…` | **Live.** Ten modules, 118 Rust tests; owner's II is admin; a first sign-in creates the user record |
| Browser chat | **Working** for the person's own words ("go to wikipedia.org", "next tab", control handover) — JS-only sites still return nothing |
| Gospel answers | **Conversational** — a read request answers from it, a rule question quotes the line it is about, no cover-page dumps |
| USER_DB / ADMIN_DB / SKILLS_DB | **Live.** Seams call them for real; archive, flags and the 15-skill registry round-trip |
| Front end `or2rw…` | **Live.** Chat, Browser, Files, Software, Settings — the repo app, deployed tonight |
| Staging `yhx6a…` | **Live.** Every change lands here first |
| Browser workstation | **Working.** Reader view, link/form inventory, cache, READ vs APP tabs, redirects followed |
| Software Center | **Live.** Ten tiles: five real workstations (Music Studio, Notes, Tasks, Calendar, Game Station), five honestly labelled |
| Game Station | **Live.** Seven chat games + chess/checkers; 20 Questions rebuilt 2026-12-13 (Tia guesses, ranks, learns — and loses gracefully) |
| Brain (model path) | **Not wired.** Rule layer answers; open questions get an honest fallback |
| Voice | **Off on purpose** (`VITE_VOICE_ENABLED`), bridge retired |

---

## Workstreams

### A. Ten modules (KIP) — done, keep honest
Built, tested, deployed. Recovered code folded in where it existed. `docs/MODULE_BUILD_STATUS.md` §1–12.
Next: nothing until the brain lands; then `orchestrator` sends model-tier work out.

### B. Storage canisters — done
Archive round-trip, violation export, Gospel + skill versions. `docs/MODULE_BUILD_STATUS.md` §13–15.
Next: a scheduled sync (the design's 4-hour heartbeat) once there is enough history to move.

### C. Front end shell — live, watch it
Chat, Files, Software, Settings, auth, Buy Tia. QA pass 2026-12-13 found and fixed five bugs
(redirects, thin-page classification, error wording, skills registry, voice toggles).
Next: Integrations, Local Access and Tia Memory are **unverified** (see §E of the QA task).

### D. Browser workstation — working, bounded
Reader view, inventory, cache, READ vs APP tabs, automatic app routing, honest fallback.
Known ceiling: sites that render in the browser cannot be read (outcalls run no JavaScript); some
sites give each replica different bytes so consensus fails. Both fall back to the real tab.

### E. Software Center — the current front line
Ten workstations (`docs/archive/2025-specs/ui-flows-archive-2.txt` ~4682):
1 Music Studio · 2 Excel · 3 PDF Tools · 4 Image Editor · 5 Vector Generator · 6 Notes · 7 Drawing ·
8 Task Manager · 9 Calendar · 10 Game Station. Video Editor belongs to the Browser page.
Order of work: Music Studio made real (WebAudio graph, presets, WAV/stem export) → Notes, Tasks,
Calendar as simple but real surfaces → the rest honestly labelled.

### F. Game Station (workstation #10) — built and live, keep it honest
Two entry points (tile, and "Tia let's play …" in any chat), three shelves:
- **Chat games, zero assets — live:** 20 Questions, Trivia, Would You Rather, Story Collab,
  Mad Libs, Text Adventure, D&D Lite. Game mode changes her text colour; "stop / done / quit /
  back to normal / end game" ends it at any point. State per user in the canister. 20 Questions
  was rebuilt on 2026-12-13 (it was inverted — the opener promised Tia guessing, the handler was
  the player asking) and now ranks candidates, guesses early, and learns the player's picks and
  attribute weights across rounds. Losing is allowed on purpose: after a loss she asks what it was,
  puts the answer in the player's book, congratulates them and offers a rematch. Evidence, including
  a lost round followed by a won one: `docs/QA_STATUS.md` §2.
- **Visual:** chess (legal moves + her commentary), checkers, then A Dark Room.
- **Story:** inkjs + uploaded `.ink`; Doom/Commander Keen need WAD/asset licensing — labelled, not faked.
Next on this shelf: game personalisation in Tia Memory (chess elo, trivia streak, games played,
inside jokes) — 20 Questions already keeps its own bounded learning state per user.

### G. Brain — undecided, backlogged
Options on the table: OpenRouter now and direct later, direct Anthropic, or Ty as a brain canister
(tiny on-chain model + outcall behind one interface). Decision is Brent's; nothing blocks on it.

### H. Voice — off until replaced
Needs a real STT/TTS provider instead of the retired bridge. One build flag turns the UI back on.

---

## Needs Brent (nothing here blocks the build)

- [x] Sign in once with the passkey — **done 2026-12-13**, the identity path works.
- [ ] OAuth client id + secret for Google, Microsoft and X, so APP tabs can do more than say "connect".
- [ ] Brain decision (G) when he wants it.
- [ ] Skill cards still pending in the DM: pm-assistant-for-ai, tia-project-context.
- [ ] Cycles: ~4 TC left in `koncv` after three canisters; fine for weeks at this rate.

---

## The tracker

GitHub Issues on this repo are the durable list — they survive a conversation reset and Brent can read
them from his phone. This file is the map; the issues are the work items. A fix closes its issue in the
same commit (`closes #N`).

| # | Issue | Area |
|---|---|---|
| 1 | Software Center: nine of ten workstations are missing | software |
| 2 | Music Studio: make the VST rack real (WebAudio, presets, WAV/stem export) | software |
| 3 | Game Station: seven Tia-led chat games | games |
| 4 | Game Station: chess and checkers with Tia playing | games |
| 5 | Game Station: DOS and ink games need assets and a licensing check | games, blocked |
| 6 | Browser: sites that render in the browser cannot be read | frontend |
| 7 | APP tabs need OAuth clients (Google, Microsoft, X) | frontend, needs-brent |
| 8 | Decide the brain: OpenRouter now, direct provider, or Ty canister | brain, needs-brent |
| 9 | Voice: replace the retired speech bridge | frontend |
| 10 | Settings: verify Integrations, Local Access and Tia Memory | frontend, QA |

Labels: `bug`, `feature`, `blocked`, `needs-brent`, `qa`, and `area:*` for kip, frontend, software,
games, brain. Filter `label:needs-brent` to see everything waiting on him.

A kanban view (GitHub Projects) needs one command from Brent's own login: `gh auth refresh -s project`.

---

## How this file stays true

Update it in the same commit as the work it describes. A workstream that changes state gets its row
changed here, not only in the hand-back message. If it disagrees with reality, reality wins — fix the file.
