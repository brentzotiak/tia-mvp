# Ownership — who touches which files

Two agents work in this repository and they must not collide. This is the lane map; `docs/ownership.json` is the
machine-readable version and `scripts/check_ownership.py` enforces it on every PR.

| Lane | Who | Owns | Never touches |
|---|---|---|---|
| **Application** | Cursor | `frontend/**`, `backend/**`, `bridge/**`, `infra/**`, `skills/**`, `tools/**`, the build files (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `dfx.json`, `canister_ids.json`) and their tests | the standard, CI, the gate scripts, the docs |
| **Standard and gates** | Spark | `STANDARD.md`, `AGENTS.md`, `CURSOR.md`, everything in `.github/**`, `docs/**`, `scripts/**`, the root docs and deploy scripts (`*.md`, `*.sh`, `*.conf`), repo hygiene files | the application code |
| **Decisions** | Brent | priority, promise, acceptance, what ships to his own canisters | code, gates, builds |

## Why the line sits there

- **The author never signs.** If Cursor could edit the gate scripts or the test matrix, a failing check could be fixed
  by relaxing the check. Giving the gates to the other lane makes that impossible rather than merely discouraged.
- **The standard belongs to the role that enforces it.** Cursor reads `STANDARD.md`; it does not write it. A rule
  change arrives as a PR labelled `standard`, from Spark, reviewed by the owner.
- **Docs sit with the reporter.** The matrix, the run records and the process docs are the evidence trail, so they are
  not edited by the party being measured.
- **Deploys are nobody's silent action.** `dfx deploy`, a canister upgrade or a front-end publish changes what Brent
  uses; it is listed for him with what changes and why before it happens.

## How a PR declares its lane

The PR carries one label: `author:cursor`, `author:spark` or `shared`. `.github/workflows/ownership.yml` reads it and
runs `scripts/check_ownership.py` over the changed files; a file outside the label's lane fails the PR.

## When a change needs both

It happens, and there is one way to do it: the TPM decides which lane leads, the PR carries the label `shared`, and
the body says in one sentence why. Two agents editing the same paths without that is a defect, not a judgement call.
