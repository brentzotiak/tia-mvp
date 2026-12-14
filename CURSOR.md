# CURSOR.md — the standing work order

Spark maintains this file. **Cursor: read it at the start of every session, take the top item under
"Now", and update its own line when you finish or get stuck.** Brent reads it to know who is doing what.

- Rules of engagement (file ownership, named commits, no deploys): [`AGENTS.md`](AGENTS.md).
- What is broken and why, with repro: [`docs/BUGS.md`](docs/BUGS.md). Every entry there maps to a task
  below.
- Where every Claude-era spec lives: [`docs/reference/INDEX.md`](docs/reference/INDEX.md).
- Order of work and Brent's product thesis: [`docs/PLAN.md`](docs/PLAN.md).

Last updated: **2026-12-14 17:10Z** by Spark.

---

## How to take a task

1. Move the item you are starting from "Now" to "In progress" with your name and today's date.
2. Work only inside its stated scope. Do not touch a file another task lists.
3. Prove it: the tests in the acceptance line, plus the browser check where the app is involved.
4. When done, move the item to "Done" with the commit hash and one line of evidence. If it partially
   works, say which part, in that line.
5. Never deploy. Spark deploys; `dfx deploy` from your side reaches a live product.

---

## Now — take the top one

### 1. The beat engine (issue #2) — the heavy lift
**Why:** it is the one surface Brent called unfinished in the Music Studio, and the spec is fully written.
**Resume from:** WIP commit `f9039df` (do not build on it blindly — read what is there, keep what works).
**Scope:** `backend/kip-wasm/src/modules/beat.rs`, `frontend/src/lib/beatLab.js`,
`frontend/src/lib/beatVocabulary.json`, `frontend/src/components/software/MusicStudio.jsx`,
`frontend/tests/beatLab.test.mjs`. Nothing else.
**Spec (Brent's):** selectable generators, up to 3 visible chained effects per generator, a 16-step
sequencer, a prompt parser (genre, instruments, adjectives), stacked follow-ups ("more filthy"), four
genre templates, offline WAV export.
**Acceptance:** `cd frontend && npm test` green including new cases for the parser and the sequencer;
`cargo test -p kip-wasm` green; the intended UI is described in the PR-ready notes so Spark can deploy
and verify with Brent. **Not done until Spark has clicked it.**

### 2. Admin in the UI (issue #13)
**Why:** Brent should never need a terminal to make an account admin, or to see that he is one. The
canister side already exists (`is_admin`, `add_admin`, `admin_count`; owner principal is admin by code).
**Scope:** `frontend/src/components/Settings.jsx`, `frontend/src/contexts/UserContext.jsx`,
`frontend/src/services/*` — front end only.
**Acceptance:** signed in as Brent, Settings says Admin; adding a second principal works; a non-admin
sees no control.

---

## In progress

_— nothing. Spark deployed the resizable chat column on 2026-12-14._

---

## Next, in this order

3. **Tia knows where she is** (issue #14) — one source of truth for tab + surface + page, sent with
   every message, and replies that use it. Front end plus `workstations.rs`.
4. **Product testing pass** (issue #15) — the customer journey, on staging then production; findings
   into `docs/BUGS.md` with repros.
5. **Non-URL navigation** (issue #12) — "go to the New York Times" should search or resolve, without
   letting "open the game station" become a URL.
6. **CI** (issue #11) — GitHub Action running both test suites; no deploy step.
7. **Browser polish** — Brent named the Browser tab as an area with gaps but has not itemised them yet.
   Spark will add the specifics here when he does; do not guess at visual changes.

## Blocked on Brent (do not start)

- **Model path** (issue #8) — the "not model-grounded yet" answers. Needs his decision on provider.
- **APP tabs / OAuth** (issue #7) — needs client IDs per service.
- **Voice** (issue #9) — the old bridge is retired; needs a replacement service chosen.
- **Game Station DOS shelf** (issue #5) — needs assets and a licensing call.

---

## Done

- 2026-12-14 — resizable chat column beside the page (`c5d34a6`); drag handle at the divider,
  double-click resets, width remembered. Limits tested in `frontend/tests/chatPanel.test.mjs`.

- 2026-12-14 — sign-in creates the user record; owner's II is admin in the canister (`b372430`).
- 2026-12-14 — browser chat obeys Brent's phrasing; Gospel answers instead of dumping the cover page
  (`1e9d88f`).
- 2026-12-14 — the bug list, the reference index, and this file (`4b1b213`, `a850e2d`).

