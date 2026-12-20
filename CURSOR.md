# CURSOR.md — the standing work order

Spark maintains this file. **Cursor: read it at the start of every session, take the top item under
"Now", and update its own line when you finish or get stuck.** Brent reads it to know who is doing what.

- Rules of engagement (file ownership, named commits, no deploys): [`AGENTS.md`](AGENTS.md).
- What is broken and why, with repro: [`docs/BUGS.md`](docs/BUGS.md). Every entry there maps to a task
  below.
- Where every Claude-era spec lives: [`docs/reference/INDEX.md`](docs/reference/INDEX.md).
- Order of work and Brent's product thesis: [`docs/PLAN.md`](docs/PLAN.md).

Last updated: **2026-12-14 17:50Z** by Cursor.

---

## Division of work (agreed with Brent, 2026-12-14)

**Cursor owns Tia's repo work from here** — the queue below is yours to take, one item at a time.
**Spark keeps three things**: deploys (never yours), a browser click-through of anything before Brent
sees it, and the brain — Tia's model seam is a separate track (board task #24) and touches
`backend/kip-wasm/src/modules/` in ways not listed below. If a change of yours needs a new canister
behaviour, say so in the item rather than doing it: the seam is Spark's side.

Everything else — the audit, the browser leftovers, the beat engine, admin in the UI, where-am-I, CI —
is yours. Work the queue top-down, keep the line updated, and leave deploys to Spark.

## How to take a task

1. Move the item you are starting from "Now" to "In progress" with your name and today's date.
2. Work only inside its stated scope. Do not touch a file another task lists.
3. Prove it: the tests in the acceptance line, plus the browser check where the app is involved.
4. When done, move the item to "Done" with the commit hash and one line of evidence. If it partially
   works, say which part, in that line.
5. Never deploy. Spark deploys; `dfx deploy` from your side reaches a live product.

---

## Now — take the top one

### 0. Tia Gospel v6.0 compile — drop in the canonical set and bump the version (Spark, 2026-12-20; Brent approved 2026-12-20 01:15 UTC)

Brent said yes to the v6.0 compile of Tia's canonical Gospel (board task #22; the approved set is now also in the
repo at `docs/gospel-v6-canonical/`).

**What to change (all in Cursor lane — `backend/kip-wasm/**`):**
1. `backend/kip-wasm/gospel/tia.md` ← `docs/gospel-v6-canonical/GOSPEL.md`
2. `backend/kip-wasm/gospel/tia_v41.md` ← `docs/gospel-v6-canonical/PERSONALITY.md`
3. `backend/kip-wasm/gospel/zo.md` ← `docs/gospel-v6-canonical/ZO_GOSPEL.md` — read the diff first: the canonical file adds a header and re-flows the framework section (~1 KB bigger); the canonical README says Zo's teaching text is unchanged, so confirm the body is the same and nothing was lost.
4. `backend/kip-wasm/src/modules/gospel.rs`: `VERSION` `"5.2"` → `"6.0"`.
5. Keep the boundary rule inside the first 2,000 characters of `tia.md` (it sits at ~char 1,472 today; `intelligence.rs`'s fallback reads only that head). Do not move it.
6. Do **not** touch the anchor store — pruning the test anchors and fixing anchor #43 ("Gospel of Tia version 5.2") are Spark's part of the rollout, on the live canister.

**Lane / proof:** PR carries `author:cursor` (gospel md files and `gospel.rs` are in your lane; `docs/gospel-v6-canonical/**` and this file are mine). Prove with `cargo test -p kip-wasm` and that the three compiled gospel files are byte-identical to `docs/gospel-v6-canonical/`'s matching files. Do not deploy — Spark builds and installs the wasm after the merge.

### 0. (done by Spark 2026-12-14) A browser that works — the relay is live AND the tab is wired

The Browser tab now renders pages in a frame through the relay, fetches through it instead of the
canister, and carries the page's own words (main content only) into her context. Verified in the
browser on staging and production: `en.wikipedia.org/wiki/Internet` renders with its images and
"Open in a real tab" above it, and `htmlToText` feeds her the article rather than the 230-language list.
Open leftovers are listed in docs/BUGS.md rows 1-2 (sites that block non-browser clients; search).

### 0b. What the wiring was (for the record)

`https://tia-browser-proxy.tia-relay.workers.dev` answers, with Cloudflare's own cert:
- `GET /health` → `ok`
- `GET /?url=<encoded>` needs header `x-tia-key` (401 without it), refuses private
  addresses (400: localhost, metadata, RFC1918, IPv6 local), returns the page with
  framing headers stripped, `<base>` injected and links rewritten back through itself.
- Verified: `example.com` 200 (611 b), `en.wikipedia.org/wiki/Internet` 200 (1.2 MB),
  a slow site returns 504 with a sentence instead of a Cloudflare 1101.
- **DuckDuckGo is blocked from Cloudflare egress** (anomaly page, or a timeout). Search
  needs a provider (Brave's free API tier is the cheap one) — do not try to fix DDG.

**The key is not in the repo and must not be.** Spark holds it and builds the production
bundle with `VITE_RELAY_URL` + `VITE_RELAY_KEY`; for local work, run `wrangler dev` with
your own key and point the two variables at `http://127.0.0.1:8787`.

**The wiring (yours):** in `frontend/src/components/tabs/BrowserTab.jsx`,
1. when the relay variables exist, `readView` shows an `<iframe src={relayUrl(tab.url)}>`
   instead of the extracted text, with `sandbox="allow-scripts allow-same-origin allow-forms"`
   and her column unchanged beside it;
2. page loads go through the relay (`fetch(relayUrl(url), { headers: { 'x-tia-key': … } })`)
   rather than `readPage` on the canister — that is what ends the `SysTransient` failures;
3. anything the iframe cannot do (logins, checkout) keeps the "Open in a real tab" button.
**Acceptance:** Brent opens Wikipedia in the tab, the page renders as a page with images,
a link inside it can be clicked and stays in the tab, and her column still answers about
it. Spark clicks this before it ships.

### 0b. (done) the relay's build, before the account existed

Brent picked the **edge proxy**. Spark wrote it: `infra/browser-proxy/` — a Cloudflare Worker that
fetches one page, strips the framing headers, adds a `<base>`, rewrites links back through itself,
checks every redirect hop for private addresses, and refuses anything without the shared key. 5 node
tests cover the SSRF guard and the HTML rewriting. It is **not deployed**: it needs a Cloudflare
account, which is Brent's step.

Nobody touches `BrowserTab.jsx` for this until Spark says the relay answers. Then the work is: show
the relayed page in an iframe (her column stays), and switch her *reading* from the canister outcall to
`/?url=`. That second part is what kills the `SysTransient` failures.

### 0b. (superseded) Proposal: a browser that works (issue #6)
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

### 2. Admin in the UI (issue #13)
**Why:** Brent should never need a terminal to make an account admin, or to see that he is one. The
canister side already exists (`is_admin`, `add_admin`, `admin_count`; owner principal is admin by code).
**Scope:** `frontend/src/components/Settings.jsx`, `frontend/src/contexts/UserContext.jsx`,
`frontend/src/services/*` — front end only.
**Acceptance:** signed in as Brent, Settings says Admin; adding a second principal works; a non-admin
sees no control.

---

## In progress

_— nothing._

---

## Next, in this order

3. **Tia knows where she is** (issue #14) — one source of truth for tab + surface + page, sent with
   every message, and replies that use it. Front end plus `workstations.rs`.
4. **The customer journey** (issue #15) — after the audit, walk the app as a customer on staging and
   production and put what feels unfinished into `docs/BUGS.md` with repros.
5. **CI** (issue #11) — GitHub Action running both test suites; no deploy step.
6. **Browser polish** — Brent named the Browser tab as an area with gaps but has not itemised them yet.
   Spark will add the specifics here when he does; do not guess at visual changes.

## Blocked on Brent (do not start)

- **Model path** (issue #8) — decided 2026-12-14: OpenRouter, and **Tia defaults to a Sonnet-class model**
  (`anthropic/claude-sonnet-*`) with the rest of the config as an admin setting. Rescue Desk gets the
  Haiku-class model through the same seam. Waiting on the key, which Spark holds and sets.
- **APP tabs / OAuth** (issue #7) — needs client IDs per service.
- **Voice** (issue #9) — the old bridge is retired; needs a replacement service chosen.
- **Game Station DOS shelf** (issue #5) — needs assets and a licensing call.

---

## Done

- 2026-12-14 — scripture anchors, Cursor. Admin pastes the NR2 block and she stores scripture and can answer from it. "promote #N" marks it for a Gospel of Tia rollout and does not write either gospel. Zo stays the frozen foundation. Not deployed.
- 2026-12-14 — Zo is read, Cursor. "Read Gospel of Zo" keeps the approved reply and then quotes the communication line from the file (never pretend, stay concise). "What does Zo say about gnosis" quotes Zo's definition. A miss in Zo no longer answers from Gospel of Tia. A follow-up in that thread stays in Zo: "read me the first anchor" is UL0, and "what does it say about gnosis" still quotes Zo. Not deployed.
- 2026-12-14 — beat engine, Cursor. Kept `beat.rs` and the kit/parser in `beatLab.js` from `f9039df`. Music Studio now has the kits, a 16-step grid, a selected generator with at most 3 effects, follow-ups ("more filthy", "slower", "more hats"), and an offline 8-bar WAV. The old rack is still there, so "add reverb 40%" is untouched. `node --test frontend/tests/beatLab.test.mjs` — 17 passed. `cargo test -p kip-wasm` did not compile here: the gnu toolchain has no `gcc.exe` (`stacker` build script). Not deployed. Spark still has to click it.
  UI for that click: Software → Music Studio. Kits and the 16-step grid are on top. Under them, four empty mixer chains. Instrument list is Drums (kick, snare and hats as one module), Bass, and Modular. FX list is TDR Nova, Valhalla Supermassive, Pancake 2, and Dirt. Click a module to open its sliders, then "Chain" to go back. "hook up the modular synth" places the synth on the selected chain. A genre does not fill the chains. The template rack below is the previous studio.
- 2026-12-14 — "go to the New York Times" issues the search (`78f4f5b`, Cursor). Verified by Spark on
  staging and production: the tab moves and the fetch then fails on `SysTransient` (docs/BUGS.md row 2),
  so the search is wired and unreadable until issue #6 is solved. Good work; deploy is Spark's.
- 2026-12-14 — resizable chat column beside the page (`c5d34a6`); drag handle at the divider,
  double-click resets, width remembered. Limits tested in `frontend/tests/chatPanel.test.mjs`.

- 2026-12-14 — sign-in creates the user record; owner's II is admin in the canister (`b372430`).
- 2026-12-14 — browser chat obeys Brent's phrasing; Gospel answers instead of dumping the cover page
  (`1e9d88f`).
- 2026-12-14 — the bug list, the reference index, and this file (`4b1b213`, `a850e2d`).
