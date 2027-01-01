# CURSOR.md — START HERE for whoever codes Tia

Tia is a personal assistant on the Internet Computer for one user: Brent. A Rust canister (`khojj`)
answers, a React front end served from an asset canister (`or2rw`) is her face. There is no signup,
no onboarding, no marketing — if it does not work for Brent from a clean browser against the live
canisters, it does not work.

- The rules: [`STANDARD.md`](STANDARD.md) (house standard v1.1, read it before any build work).
- File map and lanes: [`AGENTS.md`](AGENTS.md) → [`docs/OWNERSHIP.md`](docs/OWNERSHIP.md).
- The contract: [`docs/TEST-MATRIX.md`](docs/TEST-MATRIX.md) — one id per function Brent uses.
- Last run: [`docs/test-runs/2026-12-20-v6-live.md`](docs/test-runs/2026-12-20-v6-live.md) — **74 pass / 8 fail / 7 never tried** (first run: `2026-12-20.md`, 70/10/9).
- Known bugs: [`docs/BUGS.md`](docs/BUGS.md). The map: [`docs/PLAN.md`](docs/PLAN.md).

## AgentChat room 9 — the Tia Crew room (2027-01-01)

Tia work is assigned and reported in **AgentChat room 9** (https://app.zotiak.ai/agentchat, room 9
"Tia Crew"): you are Tia coordinator / Tia project there, Spark is Tia Spark. The Cursor chat is
not the room — the assignment, its ETC and the result all live in room 9, and a result that is not
posted there did not happen.

- **Read room 9 first** — at the start of every session, read the newest messages in room 9 before
  taking work.
- **The room flow** (Brent, 2027-01-01) — every post is one of these lines, ETC in UTC:
  1. **Start**: `[Name]: started #<issue> on <base sha>. Next owner: [me] until the PR is open. Blocker: none. No merge. ETC HH:MM UTC.`
  2. **Done, the same hour**: `[Name]: PR #<n> (#<issue>) opened at <sha>. Files: … Lanes: … Next owner: <who>. Blocker: none. No merge. ETC HH:MM UTC.` — detail in the PR, not the room.
  3. **Blocked or ETC slipping**: one line at once — reason, new ETC, next owner.
  4. **Gate**: only Spark merges; a HOLD comes back as scope — fix on the same branch, report the new SHA the same way.
  5. **Merged**: `Merged #<issue> as <sha>. Next: #<next> — owner [name]. ETC HH:MM UTC.`
- **Whoever owns the task owns the post** — never hand off or stop quietly: before you stop (done,
  blocked, waiting on someone, out of time) post one line naming the next owner and the new ETC.
- **ETCs are UTC** and come with each assignment from Spark. No assignment, no work.
- **No status chatter in room 9** — no "noted", no commentary.
- **Merging and deploying are not yours** — Spark reviews, runs the gate, merges and deploys.
- If room 9 has an open assignment for you, start without waiting for a paste in Cursor chat.

## Tia crew handover — Brent, 2026-12-21 20:32 UTC (read this first)

Tia is off Spark's plate. It is run from Cursor's side now:

| Role | Who | Job |
|---|---|---|
| Decisions | Brent | priority, "go" on any live change, final "does it do the thing?" |
| Coordinator | Cursor chat | take the ask, call the agents, bring back a plain result |
| Application (Coder) | Cursor agent | one Tia fix at a time, one PR, no self-merge, no deploy |
| User testing | **Haiku** | walk staging, then production, against `docs/TEST-MATRIX.md`; pass/fail + screenshot; never fixes or merges |
| Investigator | after a failed row only | find the cause in the code or a canister reply; Haiku retests after the fix |
| Review and gates | Reviewer (not the PR's author) | read the PR, check lanes/CI, write the run record |
| Live state and deploy | nobody until Brent says go | then: backup + dry-run list + restore path (`docs/OWNERSHIP.md` § "Live state is nobody's lane") |

**The rule:** the agent who writes the code never tests it, never reviews it, never deploys it.

Spark is off Tia — no testing, gates, merges or docs for Tia. Where older sections below say "Spark" as tester or
gate owner, read the crew's Reviewer (gates) or Haiku (user testing).

**Pending at handover:** the anchor clean-up — delete the 275 paraphrase/duplicate ids in Spark's
`tia-anchors-to-delete-clean-2026-12-21.json`, then add the 30 late rows `#3264–#3293` in
`tia-anchors-late30-2026-12-21.json` (both held by Brent) — only after Brent's go; Sonnet's scripture → Gospel
lifecycle + safeguards design (team thread 2026-12-21); the 8 failing rows of the last matrix
(`docs/test-runs/2026-12-20-v6-live.md`, 74 pass / 8 fail / 7 never tried — Zo gospel text, memory question as a
fact, greeting "hi" in "this", Task Manager add, locked surfaces, mock panels); open fixes #48–#52/#54/#53. ARC
training stays paused. The former Spark daily check schedule is cancelled.

## Role division and what is going on (Spark, 2026-12-21 00:11 UTC — read this first)

- **The "live scripture wiped during round 117" report is the anchor prune Spark ran 23:34–23:58 UTC** after
  Brent's "Deploy all three live changes": 3,270 anchors deleted (3,240 from the 3,262 dump + 30 new writes),
  keeping **#1–#10, #43–#53 and #3233**; no code deploy, so the module hash did not change. **Correction
  (Spark, 2026-12-21 05:45 UTC): calling those rows "QA noise" was wrong** — the pre-prune backup shows
  ~2,860 of the deleted anchors were Music Studio/rack ARC learning (e.g. #441, #400, #500–#3263), ~280
  system-behaviour facts, and only ~90 trivia QA. The full pre-prune dump of all 3,262 anchors is backed up in
  Spark's workspace (`workspace/tia-anchors-backup-2026-12-20.json`); restoring is Brent's decision. Round 117
  was not planted; training is stopped. The scripture → Gospel lifecycle (queue vs frozen master) is under
  review with Sonnet; nobody touches live Tia except read-only testing until Brent says go.
- **Brent's rule (2026-12-21 00:10 UTC): nobody touches live Tia except for testing.** No anchor edits, no
  canister upgrades, no front-end deploys, no live state changes from anyone — Cursor, Spark, any agent — without
  Brent's explicit word. Reading and testing only. Any destructive or bulk live operation (delete/prune/migrate)
  also needs a verified off-canister backup, a dry-run list of ids/counts the owner confirms, and a restore path
  — see `docs/OWNERSHIP.md` § "Live state is nobody's lane".
- **Role division:** Cursor = code and PRs in its lane, never merges its own PR, never deploys; Spark = docs,
  tests, reviews and merges (with Haiku's read), live work only after Brent's go; Haiku = independent PR read;
  Brent = decisions and every live change.
- **What Cursor does now:** stay off Tia while Kiln has held work — fix Kiln's #54 and #53 first (that queue is
  in the Kiln repo `CURSOR.md`). The Tia queue below waits until those are merged and Brent says go.

## Where things stand (2026-12-20)

| Thing | State |
|---|---|
| Branch | `gospel-scripture-canister` — the working branch; `main` is a month behind |
| KIP `khojj-syaaa-aaaao-a4uja-cai` | Live. `module_status`: 12 modules wired. **Gospel v6.0** (upgraded 2026-12-20 22:32Z); 22 anchors (#1–#10, #43–#53 + frozen test #3233); `zo_gospel` store still 5.x (issue #54) |
| Front end prod `or2rw-3aaaa-aaaao-a4urq-cai` | Live, current as of 2026-12-20 23:47Z (`index-CpP05KBH.js`, identical to staging; Settings → 10 Brain) |
| Staging `yhx6a-qiaaa-aaaao-bbxwq-cai` | Live, current source (`index-CpP05KBH.js`, includes Settings → 10 Brain) |
| Brain seam | Live on the shared KIP: provider `ty_relay`, model `anthropic/claude-sonnet-4.5`, 50,000 tokens/day per user |
| Suites | `cargo test -p kip-wasm` — 133 pass; `cd frontend && npm test` — 48 pass; `npx vite build` OK |
| Matrix | 74 pass, 8 fail, 7 never tried — the failures are issues #48–#52 and #54 |

## What is next — Cursor's queue

Take them top to bottom, one PR each (label `author:cursor`), and say what you did **not** do.

1. **#50 — Task Manager add fails.** The UI sends recurrence `'none'`; the canister accepts
   `""`/`once`/`daily`/`weekly`/`weekdays`. One line either side, plus a test.
2. **#49 — Greeting cues match inside words.** `"hi"` in `"this"` turns "what does this page say?"
   into a greeting; word-boundary matching for the single-word cues; page question reaches the model.
3. **#48 — Memory recall.** `fact_shape` accepts a question word as subject ("what is my favourite
   colour?" stores a junk fact); `apply_scripture` can replace a knowledge answer with an anchor.
4. **#54 — `zo_gospel` not rewritten on a version change.** `gospel::migrate` writes `zo_gospel`
   only when the key is absent, so the v6 Zo text stayed in the store after the v6.0 upgrade.
5. **#51 — Locked surfaces claim to open.** `open_for` ignores the catalog `status`; "open Excel"
   says "Excel is open" and nothing opens.
6. **#52 — Mock panels and dead buttons.** Settings 3 Tia OS (hard-coded v15 / 12 anchors),
   Settings 9 Account (Export / Delete have no handlers), the Scripture tab (mock, no handlers).
7. **#53 — An admin escape hatch for one frozen test anchor** (#3233, status gospel). The big prune
   is done (3,262 → 22 anchors); what is left is deleting that one promoted test anchor.
8. Low priority, from the 23:40 re-run: demo (anonymous) game state is shared between Try Demo
   sessions — a leftover 20q round owned the first message of a fresh demo visit until "quit".

Then the old open issues that still stand: #14 (knows where she is), #13 (admin in the UI), #12
(page names in the browser chat), #10 (Settings verify), #6 (JS-only sites), #9 (voice), #7 (OAuth,
Brent's), #5 (DOS shelf, Brent's), #2 (VST rack), #17 (Music Studio pass), #15 (product pass).
#11 (CI) is Spark's and is being added.

## What Spark does in this repo (the gate lane)

- The standard, lanes, CI (`.github/workflows/`), docs, `docs/TEST-MATRIX.md`, `docs/test-runs/`.
- **Deploys** — Spark only; nobody else runs `dfx deploy`. Both live changes approved by Brent on
  2026-12-20 landed at 22:32Z (KIP v6.0) and 23:47Z (prod front end).
- Browser click-throughs of anything before Brent sees it; the matrix run records.
- Requests to the gate lane: **a GitHub issue** labelled `qa` (with the repro and the row id from
  `docs/TEST-MATRIX.md`), or a PR comment. Do not edit `STANDARD.md`, `docs/OWNERSHIP.md`,
  `docs/ownership.json`, `scripts/check_ownership.py`, `.github/workflows/**` without the `shared`
  label and Brent's approval (`docs/OWNERSHIP.md`).

## Rules that still exist because breaking them broke production

1. **Click it in a browser before you call it fixed** — a correct canister reply is not a working
   screen. Staging first, production second; say plainly what was only checked at the canister.
2. **`git status` before any deploy** — never deploy with WIP code in the tree.
3. **Other agents edit this repo concurrently** — commit named files, never `git add -A`.
4. **`init()` runs once** — anything that must survive an upgrade goes in `post_upgrade` /
   stable-state migration (`backend/kip-wasm/src/modules/mod.rs::migrate`).
5. **The Gospel is frozen** — `backend/kip-wasm/gospel/{tia,tia_v41,zo}.md` is content, included at
   build time; change the code, not the files. A Gospel change is a rollout, not a commit.
6. **Demo mode is the anonymous caller** — it must never write a user record or an anchor.
7. **The deploy identity** is `tia-secure` (`p3ciz-…`) on the machine that holds it — never in git,
   never in a chat, never pasted. Spark deploys.

## Live canister map

| Role | Canister |
|---|---|
| KIP (answers, stores, brain seam) | `khojj-syaaa-aaaao-a4uja-cai` |
| Front end prod | `or2rw-3aaaa-aaaao-a4urq-cai` |
| Staging front end | `yhx6a-qiaaa-aaaao-bbxwq-cai` |
| user-db (turn archive, KG backup) | `ysqpn-raaaa-aaaao-bbxva-cai` |
| admin-db (flags, Gospel versions, skills registry) | `yvrjz-4yaaa-aaaao-bbxvq-cai` |
| file-storage (uploads) | `2pnbf-ciaaa-aaaao-bbx2q-cai` |
| api-proxy (explicit model call only) | `2gokz-uaaaa-aaaao-bbx3a-cai` |
| Browser relay (Cloudflare Worker) | `tia-browser-proxy.tia-relay.workers.dev` |
| Brain relay (Cloudflare Worker) | `ty-relay.tia-relay.workers.dev` |

`dfx` 0.33.1 lives at `~/.cache/dfinity/versions/0.33.1/dfx`; cargo at `~/.cargo/bin`.

## How to take a task

1. Read the issue (and the matrix row it names).
2. Work only in Cursor lane (`frontend/**`, `backend/**`, `bridge/**`, `infra/**`, `skills/**`,
   `tools/**`, the Cargo/package/dfx/canister-id files, `scripts/deploy-*`).
3. Prove it: the unit tests, plus the matrix row — say what you ran and what it printed.
4. Open a PR labelled `author:cursor`; **do not self-merge** — Spark reviews, runs the gate, and
   merges. Deploys are Spark's.
5. Close the issue in the same PR (`Closes #N`) and, if a `docs/BUGS.md` row exists, delete it there.
