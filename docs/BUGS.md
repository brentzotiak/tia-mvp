# Known bugs and limits — the honest list

Last pass: **2026-12-20**. Everything here was reproduced in the app or in a canister call;
nothing is here because it "feels" broken. If you fix one, delete its row and say in the commit
what you verified. `docs/QA_STATUS.md` holds the detail of the passes that produced this list.

Live canisters: front end `or2rw-3aaaa-aaaao-a4urq-cai`, staging `yhx6a-qiaaa-aaaao-bbxwq-cai`,
backend (KIP) `khojj-syaaa-aaaao-a4uja-cai`. Repo branch `gospel-scripture-canister`.

## Open — user-visible (last pass 2026-12-20, matrix run `docs/test-runs/2026-12-20.md`)

| # | Symptom | Where it lives | Repro | Notes |
|---|---------|----------------|-------|-------|
| 1 | Sites that refuse non-browser clients (403 like nytimes.com) fall back to "Open in a real tab" | relay / `BrowserTab.jsx` | Browser → nytimes.com | By design; JS-only sites render through the relay now. Issue #6 |
| 2 | A page question is not answered from the page: "what is this page about?" is parsed as a fact; "what does this page say?" matches the greeting cue `hi` inside "this" | `orchestrator.rs` (greeting cues, `fact_shape`) | Browser → "Ask Tia about this page…" | Issue #49 |
| 3 | Memory recall: "what is my favourite colour?" writes a junk fact instead of answering; "what's my favourite colour" quotes an unrelated scripture | `orchestrator.rs::fact_shape`, `gospel::apply_scripture` | Chat: "remember that my favourite colour is blue", then ask it back | Issue #48 |
| 4 | Task Manager: adding a task always fails ("Unknown recurrence: none") | `TasksSurface.jsx` / `tia.js` send `'none'`; `events.rs` accepts `once` | Software → Task Manager → Add | Issue #50 |
| 5 | Tia says a locked surface is open ("Excel is open") and the screen never moves | `workstations.rs::open_for` ignores the catalog `status` | Chat: "open Excel" | Issue #51 |
| 6 | Mock panels and dead buttons: Settings 3 Tia OS (v15 / 12 anchors), Settings 9 Account (Export, Delete), the Scripture tab | `Settings.jsx`, `ScriptureTab.jsx` | Settings → 3 / 9; admin Scripture tab | Issue #52 |
| 7 | `get_zo_gospel` still serves the old (5.x) Zo text: `migrate()` only writes `zo_gospel` when the key is absent, so the v6 file never reached the store | `gospel.rs::migrate` | `get_zo_gospel` 29,971 chars vs `gospel/zo.md` 30,991 | Issue #54. `get_gospel` and version 6.0 are correct |
| 8 | One frozen test anchor #3233 (status gospel) cannot be deleted: `delete_anchor` → "Gospel anchors are frozen" | anchor store; admin escape hatch | `list_anchors` shows #3233 | Issue #53 (the prune itself is done: 3,262 → 22 anchors) |
| 9 | APP tabs (Gmail, X, Slack) can be opened but do nothing | `BrowserTab.jsx`, `my_apps` | Browser → connect an app | Needs OAuth client IDs. Issue #7 — Brent |
| 10 | Voice is switched off | `features.js` (`VOICE_ENABLED`) | — | Bridge retired. Issue #9 |
| 11 | Game Station's DOS/freeware shelf is empty | `GameStation.jsx` | Software → Game Station | Needs assets + a licence call. Issue #5 — Brent |
| 12 | Settings Integrations panel stays "Loading the app list…" in demo (no identity); the canister `my_apps` call works | `Settings.jsx` | Settings → 6 Integrations in demo | Not a bug for a signed-in user; a signed-in click-through is on the next-run list (T-07) |

Fixed since 2026-12-14 (see the matrix run for evidence): the beat engine is real (kits, 16-step grid,
WAV export — S-02/S-03), the model path is live through `brain::answer` (C-03/R-01/R-02), and the
Browser tab renders pages through the relay (B-01/B-02).

Fixed 2026-12-20 evening (matrix re-run `docs/test-runs/2026-12-20-v6-live.md`): KIP at Gospel v6.0,
anchors pruned to the canonical set (#1–#10, #43–#53), #43 says 6.0, production front end redeployed
(`index-CpP05KBH.js`, Settings → 10 Brain on prod); replies no longer quote test anchors.

## Fixed recently (kept for the record of what "fixed" meant)

- **"go to the New York Times" did nothing** (Cursor, `78f4f5b`). `toPageTarget` only accepted a domain or a URL; a name is now the same DuckDuckGo HTML search the address bar uses, and surfaces ("open the game station") still return nothing. 40 front-end tests pass. **Clicked through on staging and production 2026-12-14: the search is issued, the tab moves, and the fetch then fails on `SysTransient` — row 2 above.** So the command is fixed and the answer still is not readable until the outcall problem is solved; the tab offers "Open in a real tab", which works.
- **Sign-in created nothing.** `create_user` was only called from the Signup page, so an Internet
  Identity sign-in left the user count at 0 and every turn answered as a guest. `UserContext` now
  creates the record on a first II sign-in; demo (anonymous) writes nothing. `b372430`.
- **Admin was the deploy identity.** `init()` handed admin to whoever installed the canister. The
  owner's principal is now admin from code and stable state on every upgrade. `b372430`.
- **Browser chat dropped half the sentence.** "I switch control to you.. Can you go to wikipedia.org"
  flipped the tab but never navigated; page commands are now parsed for every request in the
  message, in Brent's phrasing. `1e9d88f`.
- **Gospel dumps.** "can you read gospel of Zo as well?" pasted the document's cover page and
  "read it and learn from it" answered "not wired yet". Both answer conversationally now; a rule
  question quotes the line it is about. `1e9d88f`.
- **"What are your rules" answered "who are you".** The identity cue `what are you` matched inside
  it. `1e9d88f`.

## Traps that caused real breakage (read before changing anything)

1. **The canister saying it worked is not the app working.** Twice the reply or the command was
   right while the screen did not move. Nothing is fixed until it has been clicked through in a
   browser as a user — staging first, then production.
2. **Never deploy with WIP code in the tree.** A half-written `MusicStudio.jsx` from a failed
   background task shipped to production and broke the whole Software Center. `git status` before
   `dfx deploy`, and build from the files you intend.
3. **The repo is shared with other agents.** Commit named files only; a background task that needs
   the repo should rebuild from its own commit in a clean worktree.
4. **Migrations are additive.** `init()` only runs once; anything that must survive an upgrade goes
   in `post_upgrade` and reads from stable state (`modules::migrate()` for the Gospel).
5. **Stable state keys already in use:** `gospel`, `zo_gospel`, `gospel_version`, `next_anchor_id`,
   `admin`, `admins`, `ui:<principal>`, plus the per-module maps. Do not reuse a key for a new shape.

## How to reproduce a chat bug in one command

```bash
dfx canister call khojj-syaaa-aaaao-a4uja-cai send_message \
  '("the sentence Brent typed", variant {Text}, vec {})' --network ic
```

That shows her reply and the trace. It does **not** prove the UI did anything with it — for that,
open staging `https://yhx6a-qiaaa-aaaao-bbxwq-cai.icp0.io`, use "Try Demo", and click through.
