# Ownership — who touches which files

Two agents work in this repository and they must not collide. This is the lane map; `docs/ownership.json` is the
machine-readable version and `scripts/check_ownership.py` enforces it on every PR.

> **Handover — 2026-12-21 20:32 UTC (Brent).** Tia moved off Spark's plate to a Cursor-run crew:
> Decisions **Brent** (priority, "go" on any live change, final accept) · Coordinator **Cursor chat** · Application
> **Coder** (one fix, one PR, no self-merge, no deploy) · User testing **Haiku** (walk staging, then production,
> pass/fail + screenshot per matrix row) · Investigator (only after a failed row; finds the cause) · Review and
> gates **Reviewer** (never the PR's author; reads the PR, checks lanes/CI, writes the run record) · Live state
> and deploy: **nobody until Brent's word**. The rule stands: whoever writes the code never tests it, never
> reviews it, never deploys it. Spark no longer tests, gates, reviews or holds docs for Tia; where the sections
> below say "Spark", read the crew's Reviewer for the gate lane and Haiku for user testing.

| Lane | Who | Owns | Never touches |
|---|---|---|---|
| **Application** | Cursor | `frontend/**`, `backend/**`, `bridge/**`, `infra/**`, `skills/**`, `tools/**`; the build files (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `dfx.json`, `canister_ids.json`); the deploy scripts and nginx configs (`deploy*.sh`, `deploy*.conf`, `fix-ssl-and-kip.sh`, `cleanup-droplet.sh`, `scripts/deploy-*.sh`) | the standard, CI, the gate scripts, the docs |
| **Standard and gates** | Tia crew — Reviewer (was Spark until 2026-12-21) | the root docs (`*.md`, `*.txt`), `docs/**`, `.github/**`, `scripts/**` (except `scripts/deploy-*.sh`), `LICENSE`, repo hygiene (`.gitignore`, `.claude/**`) | the application code |
| **Decisions** | Brent | priority, promise, acceptance, what ships to his own canisters | code, gates, builds |
| **Live state** | Brent says, Spark hands, then only with his word | nothing on its own | any live change without Brent's explicit word |

## Why the line sits there

- **The author never signs.** If Cursor could edit the gate scripts or the test matrix, a failing check could be fixed
  by relaxing the check. Giving the gates to the other lane makes that impossible rather than merely discouraged.
- **The standard belongs to the role that enforces it.** Cursor reads `AGENTS.md`, `CURSOR.md` and this file; it does
  not write them. A rule change arrives as a PR from Spark, approved by Brent (see `shared` below).
- **Docs sit with the reporter.** The matrix, the run records and the process docs are the evidence trail, so they are
  not edited by the party being measured.
- **Deploys are nobody's silent action.** Writing a deploy script is code (Cursor's lane); *running* `dfx deploy`, a
  canister upgrade or a front-end publish changes what Brent uses and is listed for him with what changes and why
  before it happens.
- **Some `.md` files are code.** `backend/kip-wasm/gospel/*.md` and `skills/*/SKILL.md` are compiled into the canister
  with `include_str!` — editing one changes the canister, so they sit in Cursor's lane with the rest of `backend/` and
  `skills/`. The gospel text is Brent's own words: a change to what it says needs his yes, whoever types it.
- **Local tool settings are not tracked.** `.claude/settings.local.json` is gitignored; a repo-wide settings file, if
  one is ever needed, is `.claude/settings.json` and belongs to this lane.

## Live state is nobody's lane — a process, not a promise

The lane map covers files in git. What is live — the canisters (`khojj`, `or2rw`, `yhx6q`), their stable state,
anchors, user data, the front-end deploy, DNS — has no lane. Because people (Brent included) do not follow every
detail, the safety is **mechanical**: the tooling refuses the dangerous path instead of asking anyone to approve it.

- **No hard delete in normal operation.** A bulk or destructive change is a two-phase operation. Phase 1 produces a
  manifest of what will be touched (ids, counts, plain-language samples) from the same query that will execute.
  Phase 2 moves those rows to an archive (soft-delete) with a restore window (30 days) and a one-command restore.
  Hard purge needs the window to have passed and a second, separate confirmation.
- **Automatic snapshot first.** Every bulk op starts by taking a fresh full backup off the canister and checking it
  reads back; no verified snapshot, no op.
- **No agent classifies data.** Nobody — agent, script or PR — labels rows "junk", "test residue" or "noise". The
  tool shows samples and counts in plain words; the person picks keep / remove on the list itself.
- **The tool enforces it.** The canister refuses a bulk delete without a manifest; the standard gate checks any
  script that touches live state; the default for every agent is read-only. Brent's "go" is not the safeguard —
  the code is.
- **Not waivable** by an agent, a PR label or urgency. Changing this section needs Brent.
  *(History: on 2026-12-20 an approved anchor prune deleted ~2,860 real ARC-learning anchors that Spark had called
  QA noise; the backup saved them, the approval did not.)*

## How the patterns match

- A `*` or `?` stops at `/`. Only `**` crosses directories. So `*.md` is a **root** file only: `docs/OWNERSHIP.md`
  and `backend/README.md` are matched by `docs/**` and `backend/**`, not by the root pattern.
- A pattern beginning with `!` subtracts from its lane, and patterns are read left to right. `scripts/**` with
  `!scripts/deploy-*.sh` leaves the deploy scripts to Cursor.
- Every tracked file must match **exactly one** lane — no gaps, no overlaps. `python3 scripts/check_ownership.py tree`
  checks the whole repository against this and runs in CI; the tests in `scripts/test_ownership.py` assert the same.

## How a PR declares its lane

The PR carries **exactly one** of these labels: `author:cursor`, `author:spark` or `shared`. Other labels are ignored.
The workflow compares the label names exactly (split on commas); a label whose name merely contains one of them
(`not-shared`, `author:cursor-old`) counts for nothing, and a PR with zero or two lane labels fails.

`.github/workflows/ownership.yml` reads the PR, then:

1. Runs `scripts/check_ownership.py` over every path in the diff, with `--no-renames` so a moved file is checked at
   both its old and new path. A file outside the label's lane fails the PR.
2. **Trusts only the base branch's rules.** The script and `docs/ownership.json` are read from the branch being merged
   into (`git show origin/$BASE:...`), so a PR that edits the rules is still judged by the rules it started from.
   (The PR that introduces the gate itself falls back to its own copy once, with a warning in the log.)
3. A change to the workflow file itself ships only as a `shared` PR, because the runner executes the PR's copy of the
   workflow and it cannot vouch for its own edit.

The `lanes` check is designed to be a **required** status check on the branch that receives PRs. Until branch
protection lists it, a red run is advisory:

```bash
gh api -X PUT repos/brentzotiak/tia-mvp/branches/main/protection \
  --input - <<'JSON'
{"required_status_checks": {"strict": false, "contexts": ["lanes"]}}
JSON
```

## The gate files themselves

`docs/ownership.json`, `scripts/check_ownership.py`, `scripts/test_ownership.py` and every file under `.github/workflows/`
are listed under `gate_files` in `docs/ownership.json` (which accepts the same patterns as lanes). Changing any of them needs the `shared` label with a reason
line and Brent's approving review, so the rules cannot be relaxed by the lane they judge. CI also runs the whole-tree
check on every PR: every tracked file must match exactly one lane.

## When a change needs both

It happens, and there is one way to do it: the TPM (Brent) decides which lane leads, the PR carries the label
`shared`, the body carries a line `Shared reason: <one sentence>`, and the PR has an approving review from
`brentzotiak` on its current head commit. Nothing else unlocks the path check — not the label alone, not a reason
alone. Two agents editing the same paths without that is a defect, not a judgement call.
