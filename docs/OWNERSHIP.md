# Ownership — who touches which files

Two agents work in this repository and they must not collide. This is the lane map; `docs/ownership.json` is the
machine-readable version and `scripts/check_ownership.py` enforces it on every PR.

| Lane | Who | Owns | Never touches |
|---|---|---|---|
| **Application** | Cursor | `frontend/**`, `backend/**`, `bridge/**`, `infra/**`, `skills/**`, `tools/**`; the build files (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `dfx.json`, `canister_ids.json`); the deploy scripts and nginx configs (`deploy*.sh`, `deploy*.conf`, `fix-ssl-and-kip.sh`, `cleanup-droplet.sh`, `scripts/deploy-*.sh`) | the standard, CI, the gate scripts, the docs |
| **Standard and gates** | Spark | the root docs (`*.md`, `*.txt`), `docs/**`, `.github/**`, `scripts/**` (except `scripts/deploy-*.sh`), `LICENSE`, repo hygiene (`.gitignore`, `.claude/**`) | the application code |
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

## Live state is nobody's lane

The lane map covers files in git. What is live — the canisters (`khojj`, `or2rw`, `yhx6q`), their stable state,
anchors, user data, the front-end deploy, DNS — has no lane at all:

- **Every live change is Brent's call and needs his explicit word** — a message naming the change. No agent
  (Spark included) changes live Tia without it. A "go" covers exactly the change it names, once; it is not a
  standing permission for the next one.
- **Destructive or bulk operations** (deleting, pruning, replacing or migrating anchors or any stored data, and
  canister upgrades) need, before they run: (1) a fresh, verified full backup held off the canister, (2) a
  dry-run list of what will be touched — counts, ids and samples, (3) the owner's confirmation of that list (not
  a general "clean up the junk"), (4) a stated restore path. A row is never classified as "junk" or "noise"
  without the owner seeing the classification. *(This rule exists because the 2026-12-20 anchor prune deleted
  ~2,860 real ARC-learning anchors that Spark had called QA noise.)*
- **Default is read-only.** Testing is reads, queries and GETs; writes during a test go to a test identity or
  are recorded and listed for Brent.
- **Not waivable** by an agent, a PR label or urgency. Changing this section needs Brent.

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
