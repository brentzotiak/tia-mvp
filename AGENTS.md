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
| `docs/reference/INDEX.md` | every spec pulled out of Claude, which ones still bind, and how to re-extract the rest |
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

## Working with Spark (the other agent on this repo)

Spark (Tia's assistant, in Brent's GenTeam) also edits this repo, deploys, and answers Brent in chat.
Two agents in one tree only works if each of us is predictable:

- **Lanes:** `docs/OWNERSHIP.md` is the lane map and `.github/workflows/ownership.yml` enforces it on
  every PR. Label each PR with exactly one of `author:cursor`, `author:spark` or `shared`; a changed
  file outside the label's lane fails the PR. A change touching both lanes is `shared`, with a
  `Shared reason:` line in the body and Brent's approval — the label alone is not enough.
- **Files:** Spark says which files a change touches in its commit message. If you need a file Spark
  says it is holding, work in another area or wait — do not rewrite a file another agent is mid-way
  through. Commit named files, never `git add -A`.
- **Branch:** work on `gospel-scripture-canister`. Short-lived branches are fine; no force-push, no
  rebases of shared history.
- **Communication:** a fix that changes behaviour Brent can see gets a line in `docs/QA_STATUS.md` and
  an issue comment. If you fix something on `docs/BUGS.md`, delete its row in the same commit.
- **Deploys:** Spark deploys. Do not deploy to `ic` from your side unless Brent says so in the
  session — a bad deploy reaches a live product and costs cycles.
- **Play nice:** no drive-by reformatting, no dependency upgrades for their own sake, and restore
  anything you break before you hand back.

## What an ICP deploy actually needs (and what must never be pasted)

- **dfx** (0.33.1 here) and **cargo** (for the wasm build). Both are plain toolchains; install them
  locally.
- **An identity that controls the canisters.** The controllers of `khojj`/`or2rw`/`yhx6a`/the three
  DB canisters are the `tia-secure` identity (`p3ciz-…`) plus a wallet canister (`koncv-…`) that holds
  the cycles. Those are private keys: they live in `~/.config/dfx/identity/tia-secure` on the machine
  that deploys, they are never in git, and they are never pasted into a chat, an issue or a prompt.
  Brent keeps that decision; if you need production access, ask him to run the deploy step himself.
- **Cycles** come from the `koncv` wallet — topping up costs real ICP. Nothing in normal development
  (build, test, run the canister locally with `dfx start`) needs any.

`dfx canister call … --network ic` (read-only calls in `docs/BUGS.md`) needs no identity at all.

### Deploying from a second machine (the right way)

The `tia-secure` private key never leaves the machine it was created on, and never goes into a
chat, a repo, an issue or a prompt. To let another machine deploy, give it **its own** identity and
add that identity as a **controller** of the canisters:

```bash
# on the new machine — creates its own key, stays there
dfx identity new cursor-deploy --storage-mode plaintext
dfx identity get-principal --identity cursor-deploy     # e.g. abc12-...-xyz
```

Give Spark that **principal** (public, safe to paste). Spark runs, on the machine that holds
`tia-secure`:

```bash
dfx canister update-settings <canister> --add-controller <that-principal> --network ic --identity tia-secure
```

for `kip-wasm`, `tia-staging`, `tia-frontend` and the three DB canisters. Then the new machine can
`dfx deploy` with its own identity, and revoking it is `--remove-controller`. Cycles still come from
the wallet canister (`koncv`), so the new controller needs access to that too (or a top-up).

Adding a controller is a real grant of control — do it only for a machine Brent controls, and record
it here when it happens.

## The two canisters that are not this repo

Rescue Desk (Rescue contractor product) lives in `~/repos/rescue-app` and on the `161.35.232.166`
droplet, with its own Twilio/Stripe setup. Nothing in this repo deploys it.
