# Notes for an AI coding assistant (Cursor and friends)

This repository is Tia, a personal assistant on the Internet Computer: a Rust canister that does
the thinking (`khojj-…`) and a React front end served from an asset canister (`or2rw-…`). It is
edited by more than one agent at a time, so read the rules at the bottom before you change things.

## Build, test, deploy

```bash
# backend
cd backend/kip-wasm
cargo test                      # 118 tests, all pure/unit — no network, no canister
cargo build --target wasm32-unknown-unknown --release -p kip-wasm

# front end
cd frontend
npm test                        # node --test, the lib/ engines (beatLab, chess, pageCommands…)
npx vite build                  # writes frontend/dist, which the asset canister serves

# deploy (needs dfx + the tia-secure identity + cycles; mainnet, real money)
export DFX_WARNING=-mainnet_plaintext_identity
dfx deploy kip-wasm     --network ic --identity tia-secure --mode upgrade   # backend
dfx deploy tia-staging  --network ic --identity tia-secure                 # staging front end
dfx deploy tia-frontend --network ic --identity tia-secure                 # production front end
```

`dfx` lives at `~/.cache/dfinity/versions/0.33.1/dfx` on a fresh sandbox, and cargo via
`~/.cargo/bin` — put both on `PATH` or `dfx deploy` fails at the pre-build step.

Call the canister directly to see a reply and its trace:

```bash
dfx canister call khojj-syaaa-aaaao-a4uja-cai send_message \
  '("can you read gospel of Zo as well?", variant {Text}, vec {})' --network ic
```

## Where things are

| Path | What it is |
|---|---|
| `backend/kip-wasm/src/lib.rs` | canister entry points, stable state, users, admin, browser fetch |
| `backend/kip-wasm/src/modules/mod.rs` | the pipeline: manager → safety → orchestrator → module → safety → memories |
| `backend/kip-wasm/src/modules/orchestrator.rs` | intent routing (the rule layer; `classify`) |
| `backend/kip-wasm/src/modules/gospel.rs` | voice, the Gospel, scripture/anchors, quoting |
| `backend/kip-wasm/src/modules/workstations.rs` | the Software Center surfaces and their commands |
| `backend/kip-wasm/src/modules/browser.rs` | page fetch + extraction for the Browser tab |
| `backend/kip-wasm/src/modules/{games,beat,files,skills,events,manager,safety}.rs` | one store per area |
| `frontend/src/components/tabs/` | the app's tabs: Chat, Browser, Files, Software |
| `frontend/src/lib/` | pure logic with node tests: `beatLab`, `pageCommands`, `chessEngine`… |
| `docs/PLAN.md` | the map and the order of work |
| `docs/BUGS.md` | every known bug and limit, with repro — start here |
| `docs/QA_STATUS.md` | what a real QA pass found, and what "verified" meant |

## Rules that exist because breaking them broke production

1. **Click it in a browser before you call it fixed.** A correct canister reply is not a working
   screen; twice the app moved nothing while the canister said "done". Staging first, production
   second, and say plainly what was only checked at the canister.
2. **`git status` before `dfx deploy`.** A half-written component from a failed background task
   shipped once and took the whole Software Center down.
3. **Other agents edit this repo concurrently.** Commit named files. Do not reformat or regenerate
   whole files. If you need a clean build of someone else's work, use a clean worktree at their
   commit.
4. **`init()` runs once.** Anything that must survive an upgrade goes in `post_upgrade` and is read
   from stable state (`backend/kip-wasm/src/modules/mod.rs::migrate`, `state_get`/`state_put`).
5. **The Gospel is frozen.** It is content, not config: `backend/kip-wasm/gospel/{tia,tia_v41,zo}.md`
   is included at build time. Never edit it to change behaviour — change the code.
6. **Demo mode is the anonymous caller.** It must never write a user record or an anchor; that is
   why `UserContext` skips creation for it.

## The two canisters that are not this repo

Rescue Desk (Rescue contractor product) lives in `~/repos/rescue-app` and on the `161.35.232.166`
droplet, with its own Twilio/Stripe setup. Nothing in this repo deploys it.
