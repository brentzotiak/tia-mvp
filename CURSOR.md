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

### 0. Proposal: a browser that works (issue #6) — write the design first, build nothing yet
**Why:** Brent's words — "make it redo the whole browse so it works like a proper browser. Maybe we
can't rely on HTTP protocol… maybe it can propose something." The canister's HTTPS outcall is the wrong
tool: replicas disagree on the bytes (`SysTransient`), no JS, no images, no sessions.
**Do:** write `docs/BROWSER-PROPOSAL.md` (max ~2 pages) comparing, honestly:
1. **Edge proxy worker** (Cloudflare Worker today in front of the tab): fetch and relay the page with
   framing headers stripped and links rewritten, render it in an iframe so the person's own browser runs
   the JS. Her reading switches to the same relay, so one request gives one deterministic answer and the
   consensus failures stop. Cost, limits, what breaks (cookies, logins, CSP-heavy sites).
2. **Headless browser service** (Playwright/Chromium): full fidelity, screenshots, form fills; needs
   ~1 GB RAM per instance, so a separate box (~$5-10/mo) — the Rescue droplet has 508 MB free and one
   core, so it cannot host it beside that app.
3. **Keep "Open in a real tab" as the browser** and make Tia a reader only: cheapest, and the honest
   ceiling.
For each: what the person sees, what Tia can do, what it costs per month, what can go wrong (an open
proxy is an abuse vector: block private addresses, rate-limit, tie it to the signed-in user).
**Then** stop: the approach is Brent's call (Spark is asking him now). Do not build until it is chosen,
and do not deploy anything, ever.
**Files:** none changed in this pass; `backend/kip-wasm/src/modules/browser.rs` and
`frontend/src/components/tabs/BrowserTab.jsx` are the ones it will touch later.

### 1. The dead-button audit (issue #15) — read everything, then check every control
**Why:** Brent's words — "read full architecture and everything and test every button based on the info
it has." Nothing in the app has ever been checked control by control against the specs.
**Read first:** `docs/ARCHITECTURE_FINAL_2026-12-13.md`, `docs/PLAN.md`, `docs/archive/2025-specs/`
(the settings and UI-flow specs), then the code for each tab.
**Do:** walk every tab — Chat, Browser, Files, Software (all ten surfaces), Settings (all nine sections)
— and list **every interactive control** (button, field, toggle, menu item, link, drag handle) in a
table with: where it is, what the spec says it should do, what the code actually does, and one of
`works` / `dead` / `half` / `wrong text` / `no spec`. Read the handler and follow it to the canister call
or the local state; do not guess from the label.
**Deliverable:** `docs/BUTTON-AUDIT.md`, plus a new GitHub issue per `dead` or `half` control that is not
already covered by #2, #5-#15. Do not change code in this pass.
**Then:** Spark clicks the `works` claims and the `dead` ones in a browser before anything is filed as
final — a table is not a test, it is a map of where to test.

### 2. The beat engine (issue #2) — the heavy lift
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

### 3. Admin in the UI (issue #13)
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

4. **Tia knows where she is** (issue #14) — one source of truth for tab + surface + page, sent with
   every message, and replies that use it. Front end plus `workstations.rs`.
5. **The customer journey** (issue #15) — after the audit, walk the app as a customer on staging and
   production and put what feels unfinished into `docs/BUGS.md` with repros.
6. **Non-URL navigation** (issue #12) — "go to the New York Times" should search or resolve, without
   letting "open the game station" become a URL.
7. **CI** (issue #11) — GitHub Action running both test suites; no deploy step.
8. **Browser polish** — Brent named the Browser tab as an area with gaps but has not itemised them yet.
   Spark will add the specifics here when he does; do not guess at visual changes.

## Blocked on Brent (do not start)

- **Model path** (issue #8) — the "not model-grounded yet" answers. Needs his decision on provider.
- **APP tabs / OAuth** (issue #7) — needs client IDs per service.
- **Voice** (issue #9) — the old bridge is retired; needs a replacement service chosen.
- **Game Station DOS shelf** (issue #5) — needs assets and a licensing call.

---

## Done

- 2026-12-14 — "go to the New York Times" issues the search (`78f4f5b`, Cursor). Verified by Spark on
  staging and production: the tab moves and the fetch then fails on `SysTransient` (docs/BUGS.md row 2),
  so the search is wired and unreadable until issue #6 is solved. Good work; deploy is Spark's.

- 2026-12-14 — resizable chat column beside the page (`c5d34a6`); drag handle at the divider,
  double-click resets, width remembered. Limits tested in `frontend/tests/chatPanel.test.mjs`.

- 2026-12-14 — sign-in creates the user record; owner's II is admin in the canister (`b372430`).
- 2026-12-14 — browser chat obeys Brent's phrasing; Gospel answers instead of dumping the cover page
  (`1e9d88f`).
- 2026-12-14 — the bug list, the reference index, and this file (`4b1b213`, `a850e2d`).

