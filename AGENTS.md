# AGENTS.md — pointers for any AI working in this repo

Tia is a personal assistant on the Internet Computer: a Rust canister (`backend/kip-wasm`, live as
`khojj-syaaa-aaaao-a4uja-cai`) and a React front end (`frontend/`, served by the asset canister
`or2rw-3aaaa-aaaao-a4urq-cai`). One user: Brent.

**Read [`STANDARD.md`](STANDARD.md) before any build work.** It is the house standard and it
outranks everything below, including this file.

## The map

| Need | File |
|---|---|
| Rules of the house, roles, gates, handover | [`STANDARD.md`](STANDARD.md) |
| The work queue, what is green, what is next | [`CURSOR.md`](CURSOR.md) |
| Which files each agent owns + the PR label rule | [`docs/OWNERSHIP.md`](docs/OWNERSHIP.md), [`docs/ownership.json`](docs/ownership.json) |
| Every function Brent uses, with an id | [`docs/TEST-MATRIX.md`](docs/TEST-MATRIX.md) |
| The last matrix run and its evidence | [`docs/test-runs/`](docs/test-runs/) |
| Known bugs and their repros | [`docs/BUGS.md`](docs/BUGS.md) |
| The order of work and the product thesis | [`docs/PLAN.md`](docs/PLAN.md) |
| Brain seam (provider, cap, fallback) | [`docs/BRAIN-SEAM.md`](docs/BRAIN-SEAM.md) |
| Canonical Gospel set (v6.0) | [`docs/gospel-v6-canonical/`](docs/gospel-v6-canonical/) |

## AgentChat room 9 — where Tia work is assigned

Tia work is assigned and reported in **AgentChat room 9** (https://app.zotiak.ai/agentchat, room 9
"Tia Crew"). Read its newest messages at the start of every session, post start, result, blocker or
ETC slip there (results only), and do not wait for a paste in Cursor chat. The full rule is in
[`CURSOR.md`](CURSOR.md) — "AgentChat room 9 — the Tia Crew room".

## Build and test (exact commands)

```bash
cargo test -p kip-wasm                                      # 133 tests, no network, no canister
cargo build --target wasm32-unknown-unknown --release -p kip-wasm

cd frontend && npm test                                     # 48 node tests
cd frontend && npx vite build                               # writes frontend/dist

# read-only live calls need no identity:
dfx canister call khojj-syaaa-aaaao-a4uja-cai module_status '()' --network ic
```

Deploys are the Tia crew's gate lane only (Spark until the 2026-12-21 handover; live changes always need Brent's word). `dfx` 0.33.1 is at `~/.cache/dfinity/versions/0.33.1/dfx`; cargo at
`~/.cargo/bin`. The deploy identity (`tia-secure`) never leaves the machine that holds it — never in
git, a chat, an issue or a prompt.

## The five things agents get wrong here

1. **A canister reply is not a working screen.** Click it in a browser (staging first) before
   calling it fixed.
2. **The Gospel is frozen content**, compiled from `backend/kip-wasm/gospel/{tia,tia_v41,zo}.md`;
   change the code, not the files — a Gospel change is a rollout (the crew's Reviewer / Brent's go).
3. **`init()` runs once.** State that must survive an upgrade lives in stable memory and is loaded
   in `post_upgrade` / `modules::migrate`.
4. **Demo mode is the anonymous caller.** It must never write a user record or an anchor.
5. **Two agents edit this tree at once.** Commit named files only; stay in your lane
   (`docs/OWNERSHIP.md`); label every PR `author:cursor`, `author:spark` or `shared`.

## Who does what

- **Brent** — priority, scope, acceptance; never builds or tests.
- **Tia crew (Cursor-run, since 2026-12-21)** — Cursor chat coordinator; Cursor coder; Haiku user testing; independent Reviewer for gates/CI/docs; live changes only on Brent's word. *(Old wording: Spark held standard, gates, matrix runs, sign-off, CI, docs, deploys.)*
- **Cursor** — application code, tests, PRs.

A defect is a GitHub issue with the matrix row id and a repro; a change to the gate lane (standard,
CI, docs) is a `qa` issue or a PR comment to Spark.
