# Known bugs and limits — the honest list

Last pass: **2026-12-14**. Everything here was reproduced in the app or in a canister call;
nothing is here because it "feels" broken. If you fix one, delete its row and say in the commit
what you verified. `docs/QA_STATUS.md` holds the detail of the passes that produced this list.

Live canisters: front end `or2rw-3aaaa-aaaao-a4urq-cai`, staging `yhx6a-qiaaa-aaaao-bbxwq-cai`,
backend (KIP) `khojj-syaaa-aaaao-a4uja-cai`. Repo branch `gospel-scripture-canister`.

## Open — user-visible

| # | Symptom | Where it lives | Repro | Notes |
|---|---------|----------------|-------|-------|
| 1 | ~~Sites that render with JavaScript come back empty~~ | — | — | **Fixed 2026-12-14** by the Cloudflare relay: the page is fetched by the Worker and rendered by the person's own browser in a frame, so its JavaScript runs. Sites that refuse non-browser clients (nytimes.com 403) or Cloudflare's egress still fall back to "Open in a real tab". Issue #6 stays open for those. |
| 2 | ~~A page fetch fails with `SysTransient`~~ | — | — | **Bypassed 2026-12-14**: the Browser tab fetches through the relay, not the canister — one request, one answer. The canister path still exists as a fallback and still fails this way. Searches are the remaining case: DuckDuckGo serves Cloudflare an anomaly page, so search needs a provider (Brave free tier). |
| 3 | The beat engine is half built | `backend/kip-wasm/src/modules/beat.rs`, `frontend/src/lib/beatLab.js`, `frontend/src/components/software/MusicStudio.jsx` | Software → Music Studio → "add reverb 40%" works; "more filthy", generator picking, 16-step sequencer, offline WAV export do not | Parked in WIP commit `f9039df` after the build ran out of credits. Spec from Brent: selectable generators, up to 3 chained effects, 16-step sequencer, prompt parser (genre/instruments/adjectives), stacked follow-ups, 4 genre templates, offline WAV. Issue #2. |
| 4 | Any answer outside the rule layer gets "my reasoning layer isn't wired yet" | `backend/kip-wasm/src/modules/gospel.rs` (`voice::MODEL_PENDING`) | Chat → anything the rules do not cover ("write me a poem about the boat") | Honest placeholder, not a bug in routing: the model path is a decision Brent has not made yet. Issue #8. |
| 5 | APP tabs (Gmail, X, Slack, dashboards) can be opened but do nothing | `frontend/src/components/tabs/BrowserTab.jsx`, `frontend/src/services/apps.js` | Browser tab → connect an app | Needs OAuth client IDs per service; nothing to build until Brent has them. Issue #7. |
| 6 | Voice is switched off | `frontend/src/config/features.js` (`VOICE_ENABLED`) | — | The old speech bridge is retired; the mic and speak-back are hidden rather than left to fail. Issue #9. |
| 7 | Settings → Integrations / Local Access / Tia Memory are unverified | `frontend/src/components/Settings.jsx` | Settings → each panel | Built, never clicked through end to end. Issue #10. |
| 8 | Game Station's DOS/freeware shelf is empty | `frontend/src/components/software/GameStation.jsx` | Software → Game Station → DOS shelf | Needs bundled assets and a licensing call (js-dos: Doom shareware, Keen 4, Wolfenstein 3D; plus A Dark Room, 2048, Minesweeper, Snake). Issue #5. |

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
