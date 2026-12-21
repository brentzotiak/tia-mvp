# STANDARD.md — the house standard

Version 1.1 · 2026-12-20 · Owner: the repository owner · Copy this file, unedited except for the project block below, into the root of any repo we own: an app, a site, a canister.

**Project block** (fill in on copy):

```
repo:            brentzotiak/tia-mvp
what it is:      a personal assistant on the Internet Computer: a Rust canister (khojj) that answers, a React web front end served from an asset canister (or2rw), and the storage canisters behind her
runs on:         ICP canisters (backend + asset canister) and a web front end in the owner's browser
the main job:    open the front end, sign in with Internet Identity, type a message, get Tia's answer — then use her tabs: Browser, Files, Software, Settings, and (admin) Scripture
owner:           Brent Waters
```

Two parts. **Part A** is what an AI is told and where it lives. **Part B** is how work is done, whether a person or an agent does it. They meet in one rule: **every rule is either checkable by a command or written as a review question, and it says which.**

- `[CHECK: command]` — a machine decides. The command exits non-zero, or prints a value outside the stated bound, and the rule is broken.
- `[REVIEW: question]` — a second party decides, and answers in writing on the pull request.

A rule that is neither is not a rule; it is a wish. Delete it or rewrite it.

## 0. Precedence and change control

1. The owner's live instruction outranks this file. Say so in one line and comply.
2. This file outranks `AGENTS.md`, which outranks any tool's built-in defaults, any vendor rule file, and any skill.
3. This file is changed **by pull request only**, with the label `standard`, and by someone other than the party that wants the change.
4. **The agent under these rules may not edit them.** Not `STANDARD.md`, not `AGENTS.md`, not a rules file, not a skill — unless the owner asked for that exact edit in that turn. `[CHECK: git diff --name-only origin/master...HEAD | grep -E '^(STANDARD|AGENTS)\.md$|^\.cursor/rules/|^\.claude/' returns empty on any PR without the `standard` label]`
5. `[REVIEW: Does this PR weaken any existing rule, even by a word? Quote the rule and the diff.]` Narrowing a rule to make the work pass is the failure mode this clause exists for.


## 0.5 The three roles — one product, three workers

Brent, 2026-12-16: "we have 3 workers. TPM is me. User testing and build process monitoring is you, and coder is
Cursor. Clear roles." This section is that contract; it outranks convenience.

| Role | Who | Owns | Never |
|---|---|---|---|
| **TPM** | Brent | priority, scope, the promise a build makes, **end-user acceptance at the ship point**, money, anything a customer sees | runs a build, a terminal, a test script; edits code; debugs; types a path |
| **Build monitor & user testing** | Tia crew — Haiku for user testing (was Spark until 2026-12-21) | the standard, the gates, the matrix, the run records, the sign-off, CI, docs, defects written as tickets, the handover | writes application features without saying so; signs work it authored; hides a failure |
| **Coder** | Cursor | application code, tests, PRs, the changelog line | signs its own work; edits `STANDARD.md` or a rule file unless asked in that turn; asks the TPM to test |

### The five states every change passes through

1. **Queued** — the TPM states the priority and the promise in one sentence. Nothing starts without it.
2. **Coded** — the coder opens a PR: what changed, what did not, what it ran, what it never tried.
3. **Gated** — the tester runs gates 0–4 and the matrix rows for the change. A failure goes back to *Coded* as a
   ticket, never as a verbal note.
4. **Signed** — the tester records the artifact hash, the run file and the pass rate. The signer is never the author.
5. **Accepted** — the TPM answers one question in one sentence: does it do the thing? A no sends it back to *Coded*
   with the observation, not the diagnosis.

### What may reach the TPM

Brent, 2026-12-16: "a real dev would never give the TPM user testing — they'd say we think it's done, or we have this
issue, how do you want to address it, or how should this function?" That is the contract. Exactly three kinds of
message go to the TPM, and nothing else:

1. **"We think it's done."** One sentence of what it now does, the pass rate, the link. No steps, no test plan.
2. **"We hit this, here are the options."** The issue, two or three real choices, a recommendation and why, and what
   each costs in time or money. The TPM chooses; it does not troubleshoot.
3. **"This is a product question."** Something only the owner can decide: how a thing should behave, what a word
   should say, which of two products this is.

Everything else — a failing gate, a flaky test, a broken dependency, a machine that will not install — is a ticket
between the coder and the build monitor, and does not reach the TPM until it has a shape from the list above.

`[REVIEW: Does the PR or the handover message belong to one of the three kinds, or is it a task for the TPM?]`

### Handoff rules

- **Forward only.** No state is skipped, and no ticket is closed by the person who wrote it.
- **Evidence travels with the artifact**, not in someone's memory: run file, log tail, screenshots, hash.
- **The TPM's word decides a disagreement.** It is recorded in the PR, not argued twice.
- **A defect found after Signoff reopens at *Coded*** and the same gate that missed it gets a new check. That rule is
  why the smoke scripts exist.
- **The TPM's end-user test is the last gate, not a QA pass.** It happens once, after every mechanical gate is green,
  on the build as a stranger would meet it: open it, type, look, no coaching and nothing explained first. Its result is
  a written observation in the PR (`worked / did not work / confused me at …`), and it is the only test that can
  accept a shipment.
- **Silence is not acceptance.** A build waiting on the TPM stays waiting; it is never shipped "unless they object".

---

# Part A — the instruction layer

## A1. The file map

Only files an agent reads without being asked belong here. Everything else is a document, not an instruction.

| File | Read by | Portable? | Hard budget | What goes in it |
|---|---|---|---|---|
| `AGENTS.md` (root, plus one per subsystem) | every agent we use | **portable** | 200 lines / 8 KB, aim for 30 | what the project is, the exact build/test/lint commands, the five things agents get wrong here, "read `STANDARD.md` before any build work" |
| `STANDARD.md` (this file) | every agent, on the strength of that pointer | **portable** | no limit, read in full | the rules below |
| `docs/specs/<feature>/spec.md`, `plan.md`, `tasks.md` | the agent doing that task | **portable** | one feature each | the requirement, the approach, the numbered tasks — one promise per spec |
| `docs/TEST-MATRIX.md` + `docs/test-runs/<date>-<build>.md` | agent, reviewer, CI | **portable** | — | every checkable behaviour with an id, and a run record per build |
| `docs/DECISIONS/ADR-####-*.md` | anyone touching that decision | **portable** | one decision each | status / context / decision / consequences |
| `docs/RUNBOOK.md` | whoever is on call, human or agent | **portable** | — | start, stop, back up, restore, roll back, top five failures and what to do |
| `llms.txt` (site only, at the root path) | crawlers and agents reading the site | **portable** | 1 screen | one H1, one-line summary, links to the `.md` versions of the pages that matter |
| `.cursor/rules/<name>.mdc` | Cursor | vendor | 20 lines each | only repo-specific hard rules, or a pointer to `AGENTS.md` |
| `CLAUDE.md` | Claude Code | vendor | 1 line | `@AGENTS.md` and nothing else |
| `.claude/skills/<name>/SKILL.md` | Claude Code, and any tool on the Agent Skills standard | vendor path, portable format | 1 procedure each | a repeatable procedure: when to use it, the steps, the exit criteria |
| `CURSOR.md` / `HANDOFF.md` | the coding agent, at the start of its turn | vendor-ish | 1 page | the open work queue: what to fix, acceptance test, in the owner's words |

Rules for the map:

- **One fact, one home.** Never copy a rule into two files; copy it into one and point at it. Duplication is how a rulebook rots. `[REVIEW: Is any rule stated twice in two files?]`
- **Pointers are not content.** A line like "read `docs/RUNBOOK.md`" is fine in `AGENTS.md`; the runbook's steps are not. `[CHECK: wc -c AGENTS.md ≤ 8192]`
- **Nesting over length.** Scoped rules go in a subdirectory's own `AGENTS.md`. The nearest file wins. `[REVIEW: Does a subsystem rule live in the root file instead of beside the code?]`
- **The skill folder is for procedures, not facts.** If it has no steps and no exit criteria it belongs in `AGENTS.md`. `[REVIEW: Could this skill be two lines in AGENTS.md? Then make it two lines.]`

## A2. How a rule is written

- One rule per line, imperative, in the present tense: "Run `pnpm test` before every commit", not "tests are important". `[REVIEW: Could a new hire disagree about whether this line was followed?]`
- Exact commands with flags, never tool names: `cargo test --locked`, not "run the tests". `[REVIEW: Can the reviewer paste this line into a shell and get the same result?]`
- Only what differs from the default. Do not restate a language style guide, do not document `npm install`. `[REVIEW: Is this true of every repo using this language? Then it does not belong here.]`
- Say what to do, not what to avoid, wherever possible. A prohibition gets a replacement beside it: "Never edit `dist/` — change `src/` and rebuild." `[REVIEW: Does every "never" have a "instead"?]`
- The file states its own size budget at the top and the reviewer enforces it. `[CHECK: scripts/check-standard (or a CI step) fails if any always-read file is over budget]`

## A3. Never in an instruction file

- Secrets, tokens, API keys, passwords, connection strings, real customer data. `[CHECK: gitleaks detect --no-git -v on the instruction files]`
- Task state ("we are currently fixing the login bug") — that belongs in the task, the spec or the handoff file, and is stale within a day. `[REVIEW: Will this line be wrong in a week? Then it is not a rule.]`
- Anything an agent can derive from the code: file lists, function names, the route table. `[REVIEW: Did the author paste output instead of a rule?]`
- Links to private artifacts a reader may not be able to open. `[CHECK: every URL in an instruction file returns 200 or 401/403 for an authorised reader, never 404]`

## A4. Guardrails against rule erosion

Instruction files are now edited by the agents they govern, and that is measured: in the 100 most-starred repos on GitHub, 52 carry agent instructions, 33 have instruction commits with AI as author or co-author, and the share rose from 6% to 22% in the year to November 2026. The stated risk is an agent weakening a rule to make its own work easier, in a one-word diff nobody notices.

- Any diff to an always-read file is its own pull request. `[CHECK: instruction files appear in no other PR]`
- That PR names the rule changed, the reason, and what got harder as a result. `[REVIEW: Is the change narrowing a rule? Who benefits — the product or the agent?]`
- A different agent or a person approves it, and must state that no other rule changed. `[REVIEW: Quote the before and after of every changed line.]`
- Deleting a rule needs a named reason, not silence. `[CHECK: no deletion without a line in the PR description starting "Removed:"]`

## A5. Vendor shims — keep them empty

The portable file is `AGENTS.md`. Everything else is a two-line adapter so that the portable file is the only place content lives.

```md
<!-- CLAUDE.md -->
@AGENTS.md
```

```md
---
description: Project rules (see AGENTS.md and STANDARD.md)
alwaysApply: true
---
Read AGENTS.md, then STANDARD.md, before changing anything. Nothing else is in this file on purpose.
```

- A vendor file that grows past its pointer is a bug in the map, not a feature. `[REVIEW: Does the vendor file contain a rule that AGENTS.md does not?]`

---

# Part B — the build standard

## B0. The join

Every rule below appears somewhere an agent reads it (Part A), and is checked either by a command or by a reviewer's written answer. No rule exists only in a meeting.

| Part B rule | Told where | Checked how |
|---|---|---|
| branch and commit shape | `AGENTS.md` | `[CHECK]` commitlint in CI |
| author is never the reviewer | `AGENTS.md`, PR template | `[CHECK]` a required review from a non-author; `[REVIEW]` the recorded verdict |
| test at each level, no blank rows | `STANDARD.md` §B4–B5, `docs/TEST-MATRIX.md` | `[CHECK]` matrix has no blank cell or `never tried` row for a release build |
| install and drive before handover | `STANDARD.md` §B6, stage 4 | `[CHECK]` the stage-4 script's exit code |
| secrets stay out | `AGENTS.md` | `[CHECK]` gitleaks |
| error and log shape | `AGENTS.md` | `[CHECK]` the contract test on the error body |
| UI budgets | `AGENTS.md`, `STANDARD.md` §B11 | `[CHECK]` axe-core for pages, the stage-4 TTFT/window budgets for a desktop, Lighthouse for a web page |
| one promise per build | `STANDARD.md` §B2 | `[REVIEW]` the PR's "what this does not do" line |

## B1. Branches and commits

- One long-lived branch, **`master`**, always releasable. Work happens on short-lived branches off it. `[REVIEW: Is this branch older than two days? Why?]`
- Branch names: `feat/<slug>`, `fix/<slug>`, `chore/<slug>`, `spec/<slug>`, `standard/<slug>`. `[CHECK: a name-pattern CI step on the PR head ref]`
- Commits follow Conventional Commits 1.0.0: `type(scope): summary`, imperative, ≤ 72 characters, blank line, then why. Types: `feat`, `fix`, `chore`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`. `[CHECK: commitlint --from origin/master --to HEAD]`
- A commit is one logical change and compiles on its own. `[CHECK: build + unit tests at each commit in the PR, not only at the tip — or squash the history and say so]`
- Every commit that closes a task says `Refs #<n>` or `Closes #<n>`. `[CHECK: grep the log for a ref in fix/ and feat/ commits]`
- No generated files, no lockfile churn from an unrelated tool, no formatting-only commits mixed with behaviour. `[REVIEW: Is any of this diff the author's editor talking?]`

## B2. Pull requests — one promise each

- One PR does one thing, stated as a sentence a non-engineer understands: "the chat page answers, in the packaged app, with the network on". `[REVIEW: Does the PR description say one thing, or a list?]`
- A PR carries: what changed and why; how it was verified, with the command and its output pasted or linked; **what it does not do**; the risk and the rollback. `[REVIEW: Is the "does not do" line present and honest?]`
- Size: ≤ 400 changed lines excluding lockfiles, snapshots and generated code. Past that, split it or explain in the description why it cannot be split. `[CHECK: a PR-size check in CI, warning at 400, failing at 900]`
- A draft PR is a draft: it may not be installed by anyone, and it may not be described with a word that means finished. `[REVIEW: Is the thing being called done on a draft?]`

## B3. Review — the author is never the reviewer

The failure this rule exists for: an agent, or a person, judging its own work and calling "it compiles" a result. The rule has no exceptions for small changes, for "obvious" ones, or for the same model in a new window.

- **The author does not approve.** Not the person who wrote it, not the agent that wrote it, not the same agent session resumed. `[CHECK: branch protection requires one approving review from a non-author; GitHub's own author check is not enough when a bot is the author — record the reviewer's identity in the PR]`
- **The reviewer did not write it and is a different agent or model from the one that did** where an agent reviews an agent. `[REVIEW: Name the reviewer and the model. Is it the same one that opened the PR?]`
- **The reviewer runs it**, or reads the run file the author attached and checks the ids against `docs/TEST-MATRIX.md`. A reviewer who only reads the diff has not reviewed. `[REVIEW: Which command did you run, and what did it print?]`
- The review answers, in writing, these seven questions:
  1. Does the change do what the description says, and nothing else?
  2. What could a user do that this does not handle — empty input, no network, a double click, a restart mid-job?
  3. Do the tests prove the claim, or do they assert that a mock was called?
  4. Is any error swallowed, any promise dropped, any `catch` empty?
  5. Any secret, key, token, personal datum in the diff or the logs?
  6. Any new dependency — justified, licensed, maintained?
  7. Does this weaken any rule in `STANDARD.md` or `AGENTS.md`?
  `[REVIEW: All seven answered, none blank]`
- Verdict is one of three, recorded on the PR: `approved`, `approved with follow-up filed` (with the issue number), `changes required` (with the ids that failed). `[REVIEW: Is the verdict one of the three, or a paragraph of praise?]`
- A reviewer may not approve a release build whose matrix has a blank row. `[CHECK: matrix-completeness step]`

## B4. Tests, by level — what belongs where

The shape is not the argument; the assignment is. Each level has one job, and a test that could sit at two levels sits at the lower one.

| Level | Proves | Belongs here | Does not belong here |
|---|---|---|---|
| **Static** | it type-checks and passes the linter | types, lint, format, dead code | anything about behaviour |
| **Unit** | one function's logic | pure computation, parsing, pricing, state machines, validation | network, disk, framework, database, time (inject it) |
| **Contract** | the real interface has the shape we promised | HTTP status and body shape from the **built** service; CORS preflight from the webview's origin; canister method signature and return type; CLI exit codes and stderr shape | business rules |
| **Integration** | two real parts work together | service + database with a real instance, engine + model file, canister + caller | the UI |
| **End-to-end** | the user's journey works through the real door | one test per critical journey, driven through the UI or the public API, in the packaged build | exhaustive permutations |
| **Install and drive** | a stranger can get it and use it | install on a clean machine, launch, do the main job, restart, reinstall, uninstall | anything that needs a terminal or a build on that machine |

- Every port — HTTP, IPC, stdio, canister boundary, file format — has at least one contract test, because that is where our failures have actually been: a health endpoint that answered while the chat POST failed with no CORS headers, and a window that could talk to a service the packaged app could not reach. `[CHECK: one contract test per port, listed in the matrix]`
- Slow and flaky tests do not get deleted; they get quarantined with an issue and a date. A quarantined test may not be counted as a pass. `[CHECK: matrix row state must be pass / fail / never tried / quarantined where quarantined names an issue]`
- A bug fix adds the test that would have caught it, in the same PR. `[REVIEW: Where is the test for this bug?]`

## B5. The test matrix is the contract

`docs/TEST-MATRIX.md` lists every checkable behaviour with a stable id, and a run file per build records the result. This is the only acceptable form of "it works".

- Ids: `W` window/launch, `E` engine/service, `M` model or main job, `T` transport/contract, `L` logging and errors, `P` performance and budgets, `I` install/upgrade/uninstall, `R` recovery (restart, kill, network loss). `[REVIEW: Is any row without an id?]`
- Every row has a precondition, an action, an expected observable result, and the command or click that produces it. "Works" is not a result. `[REVIEW: Can a stranger run this row from the text alone?]`
- A run file records: build id, commit, date, machine, OS, and one state per id. `[CHECK: docs/test-runs/<date>-<build>.md exists for every artifact that left CI]`
- **A `never tried` row blocks handover exactly as a blank row does.** Not "we'll check later", not "covered by unit tests". Fill every row; a row that genuinely could not be run is marked `never tried` with why and who owns it, it is never counted as a pass, and the build is not handed over. The pass rate is `passed / total` over every row; a `never tried` row leaves the build short of release. `[REVIEW: Does this release run file have zero blank cells and zero `never tried` rows? If not, why is a handover being proposed?]`
- The matrix is never edited in the same PR as the code it tests, unless a new id is being added. `[REVIEW: Was an expectation changed to match the code instead of the requirement?]`

## B6. CI gates — what blocks a merge

Required checks on `master`, all of them blocking:

1. Build from a clean checkout, pinned toolchain, `--locked` / lockfile unchanged unless the PR changed it. `[CHECK]`
2. Types and lint, no warnings suppressed without a comment naming why. `[CHECK]`
3. Unit and contract tests. `[CHECK]`
4. End-to-end tests against the packaged artifact, not the dev server. `[CHECK]`
5. Secret scan over the diff and the built artifact. `[CHECK: gitleaks]`
6. Dependency audit: no new high or critical advisory; licence allowlist (see B8). `[CHECK]`
7. Bundle and image size budget, and UI budgets for anything with a screen (B11). `[CHECK]`
8. PR size and commit shape. `[CHECK]`
9. Instruction-file diff restricted to its own `standard` PR. `[CHECK]`
10. **Install and drive, on a clean machine, for every artifact that will be handed over.** Scripted, non-interactive where possible, and it either passes or there is nothing to download. `[CHECK: the stage-4 script's exit code, artefacted in the run]`

11. **A canary runs every gate against known-bad builds, and a gate that stays green on one fails the build.** The two permanent canaries are the 2026-12-16 self-spawn build and the relative-import build; either passing a gate means the gate is decorative. `[CHECK: canary.yml runs the gate set against both artifacts; a gate that passes either one exits non-zero]`
12. **The clean-machine run leaves evidence, not just an exit code**: a screenshot of the window, a screenshot after a real exchange, the engine log, and the pass count. `[CHECK: the stage-4 job uploads kiln-stage4-evidence on pass and on fail; a run with no evidence is not signed]`
- Artifacts are built by CI from a tag or a merged commit, never on a laptop, never re-zipped afterwards. `[CHECK: artifact name carries the commit sha; the build log names it]`
- A red check is not overridden. An owner may cancel a release; nobody may tick past a failing gate. `[REVIEW: Was any gate skipped, and who said so?]`

## B7. Versioning, changelog, release, rollback

- Semantic Versioning: `MAJOR.MINOR.PATCH`. Under 1.0.0 while a stranger has not yet installed it and used it, and say that in the README. `[REVIEW: Is this 1.0.0 before anyone outside has run it?]`
- Every artifact carries its version and commit: window title, About screen, `/health` body, canister metadata. `[CHECK: the running app reports the same version as the tag]`
- `CHANGELOG.md` in Keep a Changelog form, newest first, grouped Added / Changed / Fixed / Removed / Security, with the date. Written from merged PR titles, not from memory. `[CHECK: an entry exists for the version being released]`
- Release notes for the owner are one paragraph: what is better, what is still missing, what to try first. `[REVIEW: Is there a line a non-technical reader can act on?]`
- **The previous version stays downloadable and installable for as long as the new one is offered.** `[CHECK: the last release's artifact still resolves]`
- Rollback is a documented, exercised step, not a hope: previous artifact, previous schema, previous config. `[CHECK: rollback performed once per release line, recorded in the run file]`
- **The user's data belongs to the user**: an export produces one portable file that contains their conversations, settings and licence state, and an import restores it on a clean install. `[CHECK: export → uninstall → reinstall → import restores a conversation, a setting and the licence state]`
- **Uninstall is documented to the byte**: what it deletes, what it deliberately keeps (licence, imported models, pack files), and where the kept files live. `[CHECK: after the stage-4 uninstall, every file left behind is one the doc names]`
- Risky behaviour ships behind a flag that can be turned off without a release. `[REVIEW: What is the off switch for this, and who can reach it?]`

## B8. Dependencies and licences

- No new runtime dependency without four facts in the PR: what it replaces, its licence, its size at runtime, and how alive it is (a release in the last 12 months, no unpatched critical advisory). `[REVIEW: Four facts, or the dependency is not merged]`
- Allowed by default: MIT, Apache-2.0, BSD-2/3-Clause, ISC, MPL-2.0, Unlicense, CC0. Requires a decision: LGPL, EPL, and anything with a field-of-use or non-commercial clause. Not allowed in something we ship closed: GPL, AGPL — a dependency that pulls them in is a licensing wall, not a preference. `[CHECK: a licence allowlist step over the dependency tree; SBOM diff in the PR]`
- Every release emits an SBOM (CycloneDX or SPDX JSON) and keeps it with the artifact. `[CHECK]`
- New source files carry an SPDX header (`SPDX-License-Identifier: <id>`), and licences live in `LICENSES/`. `[CHECK: reuse lint]`
- **`THIRD_PARTY_NOTICES.txt` ships inside the installer**, generated from the SBOM at build time, not written by hand. `[CHECK: the installed tree contains it; every package in the SBOM has a line]`
- **The bundled model is a dependency with a licence**: name the weights, their licence and where the licence file sits, and check it against the allowlist before packaging. Qwen2.5 ships under different terms by size (Apache-2.0 for the small ones, the Qwen licence above that), so swapping a model for a bigger one is a licence decision, not a config change. `[CHECK: the model directory's licence file is parsed and matched to the allowlist; the SBOM names the model and its licence]`
- A dependency that stops being maintained is a scheduled task, not a surprise. `[REVIEW: Which dependency here is the one that will bite us in a year?]`

## B9. Secrets and configuration

- No secret in the repo, in the history, in an artifact, in a log line, or in a chat message. `[CHECK: gitleaks in pre-commit and in CI; scan the built artifact too]`
- Config comes from the environment or an OS keychain, never a committed file. `.env.example` documents the names with dummy values. `[CHECK: the app starts with every name in .env.example set to a test value]`
- A secret that has ever been exposed is rotated before anything else happens, then removed from history. `[REVIEW: Was it rotated, or only deleted?]`
- The app tells the user which capability is missing when a key is absent, in a sentence, not a stack trace. `[REVIEW: What does the user see with no key?]`
- **Loopback is not trust.** The engine binds `127.0.0.1` only, and every request carries a token minted per launch and passed to the window through its own environment. Nothing else on the machine gets a free API. `[CHECK: the smoke asserts 401 with no token, 403 or 421 on a foreign Host header, and 415 on text/plain]`
- **Approval is the engine's decision, not the window's.** A tool call the user has not approved is refused by the engine, and the refusal is what the log and the tests see — closing the window does not turn into consent. `[CHECK: a forced approval-required call with no approval returns a refusal from the engine, asserted in the matrix]`
- **Egress register.** Every outbound host the app may contact is named with the reason, and the app contacts nothing else. A new host is a rule change. `[CHECK: the stage-4 run executes with Windows Firewall outbound block rules scoped to the installed binaries — every destination outside `docs/EGRESS.md` is blocked, loopback exempt — and WFP packet-drop audit (event 5152) on; `packaging/windows/smoke-egress.ps1` asserts that no destination outside `docs/EGRESS.md` was attempted, and records the block ranges and audit events in `egress.txt`]`
- **Key register.** Every secret has a row: what it is, who holds it, where it lives, what it can reach, what breaks without it, and the date it must next be rotated. `[CHECK: `docs/KEYS.md` has one row per secret in `.env.example` and per repository secret]`
- Rights are the minimum: a token scoped to one repo, one bucket, one table. `[REVIEW: What can this credential do that it does not need to?]`

## B10. Errors, logging, telemetry

- One error shape everywhere: `{code, message, cause, request_id}` (or the language's equivalent), with a stable machine-readable `code`. `[CHECK: a contract test asserting the shape on a forced failure]`
- No empty `catch`, no swallowed error, no `print` in shipped code, no error that reaches the user as a stack trace or a raw status. `[CHECK: lint rules for empty catch and bare print; `[REVIEW]` what the user sees]`
- Every failure the user can hit has a sentence in their language and a code they can quote to us. `[REVIEW: Read the message aloud. Would a stranger know what to do next?]`
- Logs are structured (JSON lines or key-values) with level, timestamp, component, request id; one line per event; no multi-line dumps. `[CHECK: a log-shape test against the first 100 lines of a run]`
- Never log secrets, tokens, full request bodies, or personal content by default. Debug logging is off by default and says so when on. `[CHECK: gitleaks and a regex pass over captured logs; `[REVIEW]` is anything here a user would object to?]`
- **Redaction is tested, not promised**: a run that handles a prompt, a licence key and a user path leaves a log and a diagnostics bundle with none of those values in them. `[CHECK: sentinel values planted in the run are absent from engine.log and the diagnostics export]`
- **The user sees what diagnostics contain before they leave.** `[REVIEW: Open the bundle as the user would. Is there anything in it you would not send us?]`
- **Crash reporting is off by default, and this rule is the only one that governs it.** A build contacts no crash endpoint unless `docs/EGRESS.md` names that endpoint, the user is told at first launch, and the setting can be turned off in front of them. With it off — which is how Kiln ships — a crash reaches us only because the user sends the diagnostics bundle B10 already makes exportable, and the run file says so rather than promising telemetry we do not have. `[REVIEW: With crash reporting off, how would we hear about a stranger's crash — and does the answer name something the build actually does?]`

## B11. UI — accessibility and performance budgets

Applies to any screen: web page, desktop window, mobile.

- Target **WCAG 2.2 AA**. Concretely: text contrast ≥ 4.5:1 (≥ 3:1 for large text and UI boundaries), every control reachable and operable by keyboard, visible focus, no keyboard trap, form fields labelled, 200% zoom without loss, no interaction that needs a mouse, motion respects `prefers-reduced-motion`. `[CHECK: axe-core with zero serious or critical violations, plus one manual keyboard-only pass through the main job recorded in the run file]`
- Performance budgets are measured on the built artifact, on the floor machine, and they are the ones the product actually has. **A packaged desktop window is not a web page**: Lighthouse's LCP/INP/CLS and a throttled connection measure a network the app does not use, so they are not the gate here (they stay the gate for anything we ship as a page — `zotiak.ai`, a dashboard, a form). For the desktop: **warm time to first token ≤ 3 s** on the bundled model, **launch to first answer ≤ 30 s**, and **window visible within 10 s**. `[CHECK: the stage-4 run records `window-visible-ms`, `launch-to-first-answer-ms` and `warm-ttft-ms` in `footprint.txt`; a run above any budget fails]` Responsiveness while a reply streams is a review, not a number this runner can see from outside the window: `[REVIEW: While a reply streams, type in the composer — does any character take longer than 200 ms to appear?]`
- **The memory requirement is a property of the model that is loaded, not a number on a box.** Kiln sells one app to many laptops, so the requirement is derived: weights + KV cache at the chosen context + about 700 MB of shell and engine. The bundled 0.5B Q4_K_M (398 MB of weights) fits in under 2 GB, so a 4 GB machine runs the product as shipped; a user who imports 7B needs roughly 6–7 GB, and 14B roughly 11–12 GB. The app states that number before it loads anything, and refuses with a sentence when the model cannot fit — it never swaps itself to death and calls it slow.
- **The floor machine is named and enforced, not assumed**: CPU, RAM and GPU presence are written down, the numbers in this section are measured on it, and a budget measured on a faster machine does not count. Stage 4 starts the app inside a Windows Job Object with `JOB_OBJECT_LIMIT_JOB_MEMORY` set to **5 GB** and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, so a 16 GB runner cannot paper over a machine that would die on 8 GB of real RAM; the run prints the CPU, the RAM, the job's memory limit and the peak working set of shell + engine + model into `footprint.txt`. A run on an uncapped runner proves nothing about the floor. `[CHECK: footprint.txt names the job memory limit (5120 MB), the peak working set and the TTFT; the stage fails if any process in the job outlives the app]`
- **The bundled-model budget is 2 GB resident, and it is a gate**: a build over it fails stage 4, because a desktop app that eats a phone's worth of RAM is not the product we said it was. `[CHECK: footprint.txt in the stage-4 evidence carries the machine and the peak working set; the run fails above 2000 MB; the run file repeats both]`
- **A model that does not fit is refused, not attempted**: the requirement is computed from the file before load, compared with available memory, and the user gets the two numbers and what to do. `[CHECK: matrix M-09 — import a model larger than available RAM; the app names both numbers and refuses, and the machine does not thrash]`
- Empty, loading, error and offline states exist for every screen that fetches. A spinner with no timeout is a failure. `[REVIEW: Show me the empty state and the error state]`
- Text is not an image; the window resizes to its minimum without clipping a button. `[REVIEW: Screenshot at the smallest supported size]`
- Nothing on screen claims something the build does not do. Feature lists match the matrix. `[REVIEW: Is every promised feature a green row?]`

## B12. Documentation

- `README.md`: what it is in one sentence, who it is for, how to install it (link, not steps), one screenshot, the version and what it does not do, where to report a problem. `[REVIEW: Can a stranger decide in ten seconds whether this is for them?]`
- `docs/DECISIONS/ADR-####`: one file per decision that is expensive to reverse, in Nygard form — status, context, decision, consequences, and the alternatives rejected with the reason. `[REVIEW: Is a rejected alternative recorded, or only the winner?]`
- `docs/RUNBOOK.md`: start, stop, back up, restore, roll back, rotate a secret, and the top five failure messages with the exact text and the action. `[REVIEW: Follow it on a machine that is not yours. Does it work?]`
- `CHANGELOG.md`: see B7. `[CHECK]`
- Docs are updated in the same PR as the behaviour. A doc that describes the old behaviour is a bug. `[REVIEW: Which sentence in the README is now false?]`

## B13. Incidents

Anything that ships broken, reaches a customer, or costs money.

- Stop, make it safe (roll back or flag off), then write. `[REVIEW: Was the rollback the first move?]`
- A blameless postmortem within 48 hours in `docs/incidents/<date>-<slug>.md`: impact in the user's terms, timeline with times and zones, what we believed and what was true, why the gates did not catch it, and action items with an owner and a date. `[REVIEW: Does it explain the misses in the gates, not just the bug?]`
- **Every incident adds a row to `docs/TEST-MATRIX.md` or a test to the suite, in the same PR as the fix. An incident without a new test id is not closed.** `[CHECK: the incident file names a test id that exists]`
- No blame in the text, and no "human error" as a cause — the cause is the design that let a human err. `[REVIEW: Would the person involved recognise this as fair?]`

## B14. Canister and hosted-service addendum

Same standard, plus what the platform makes unforgiving.

- The build is reproducible from the repo: pinned `dfx`, pinned toolchain, `--locked`, no local edits to the artifact. `[CHECK: a CI build whose wasm hash matches the deployed hash]`
- **Upgrades are a tested path, not a deployment**: `pre_upgrade`/`post_upgrade` and stable-memory layout are covered by a test that upgrades a canister holding real data, and a restore from a backup is exercised once per release line. `[CHECK: an upgrade test in the matrix with data present; R-row for restore]`
- Cycles and quota are monitored with an alert threshold and a top-up runbook; nothing runs unattended without a stated budget. `[CHECK: the runbook names the threshold and the top-up command]`
- Anything on chain is public: no secrets in state, no personal data that need not be there, and a comment to that effect. `[REVIEW: Would we be comfortable if a customer read every byte of this state?]`
- Hosted services: one environment variable flips staging to production, and the flip is logged with who did it and when. `[CHECK: the deploy log line exists]`

## B15. Handover to the owner

The last step is the one every process forgets, and the one that decides whether the work was real.

- What the owner receives: **a link, a pass rate, one sentence on what changed, and one sentence on what it still does not do.** The pass rate is written `passed / total` over every matrix row, and a `never tried` row is never counted as a pass: per B5 it blocks the handover, so the owner gets one line saying which rows were not run and nothing to download. `[REVIEW: Are those four things present, and nothing else — and is every row run?]`
- Never a build procedure, a test plan, a path, a terminal command, or an environment setup. If it needs one of those to start, it is not ready. `[REVIEW: Read the handover as the owner. Is there a command, a path, a login or a step in it?]` — a chat message cannot be linted for that, so the review is the gate and the handover is written last, from the run file, not from the PR.
- Never ask the owner to test. The verification already happened, on a machine that is not the author's; the owner's first contact with the artifact is the one that works. `[REVIEW: Does the handover ask the owner to do something?]`
- If stage 4 failed, the owner gets one line saying so and nothing to download. `[CHECK: no artifact attached when the install stage failed]`
- **The support promise travels with the build**: what we fix, how fast, where to report it, and what we do not support — beside the download, not in a conversation. `[REVIEW: Is the promise on the same page as the link?]`
- One promise per handover. "It also does X" is a different build. `[REVIEW: How many things does this handover promise?]`

---

# Part C — the five hard lessons, and the rule each became

Written after a day of builds that were called finished and were not. Each lesson is now a rule above; this is why none of them are optional.

1. **The author is never the verifier.** An agent that checks its own work is grading its own homework, and so is a person. It becomes §B3 and the seventh review question. Where a tool does not support a non-author review, the reviewer's identity is recorded in the PR by hand.
2. **Install and drive, on a clean machine, or it is not built.** Compiling is not running; running on the author's machine is not running. It becomes the stage-4 gate in §B6 and the whole of §B15. Everything before it is a draft, and must be called one.
3. **One promise per build.** A build that fixes four things cannot be reviewed, cannot be tested, and cannot be rolled back — and when it fails, nobody knows which of the four did it. It becomes §B2 and the last line of §B15.
4. **The test matrix, with no blank rows.** Prose cannot be re-run, and "it works" cannot be checked by the next person. It becomes §B5: an id per behaviour, a run file per build, and a blank row that blocks the download.
5. **Never ask the owner to test or to open a terminal.** The owner pays for outcomes, not for verification steps, and the last person able to debug is the one being handed a broken build. It becomes §B15, and it is why every gate above exists: so that the owner's only job is to use the thing.

---

# Adoption map — what we took, and from where

| Adopted | Source | What it gives us |
|---|---|---|
| `AGENTS.md` as the one always-read file, nested per subsystem | agents.md (open format, stewarded by the Agentic AI Foundation under the Linux Foundation) | one portable instruction file read by 30+ agents |
| `SKILL.md` folders for repeatable procedures | Agent Skills, agentskills.io (donated to the same foundation, Oct 2026) | procedures load on demand instead of bloating the always-read file |
| `spec.md` / `plan.md` / `tasks.md` per feature, plus a converge-until-verified loop | GitHub Spec Kit (MIT) | the artifact shape, and a definition of done that is a check, not an opinion |
| `bugfix.md`: current / expected / unchanged behaviour | Kiro specs (AWS) | a bug fix has to say what must *not* change |
| Branch, commit and changelog shapes | Conventional Commits 1.0.0, Semantic Versioning 2.0.0, Keep a Changelog | machine-readable history, generated changelogs, versions that mean something |
| Review as a written verdict against fixed questions | Google eng-practices review guide | a reviewer who must answer, not admire |
| Test levels and their boundaries | the testing pyramid/trophy debate; Google's test sizes | a rule for which test lives where, so the suite stays fast and honest |
| Contract tests at every port | our own failure: health answered while chat could not | the boundary is tested where the users cross it |
| `llms.txt` + `.md` twins on our sites | llmstxt.org (Jeremy Howard, v2.1) | a site an agent can read without scraping |
| Licence and provenance hygiene | SPDX, REUSE 3.3 | a licence answer in one command, on any file |
| Blameless postmortems that must add a test id | Google SRE postmortem culture, plus our rule | incidents make the matrix stronger, not just the story longer |
| ADRs in Nygard form | adr.github.io | decisions that outlive the conversation |
| UI budgets: WCAG 2.2 AA, LCP/INP/CLS | W3C; web.dev Core Web Vitals | accessibility and speed as pass/fail, not taste |

*Author: Spark, for Brent Waters. Version 1.0, 2026-12-16. Copy freely into repos we own.*


---

# Appendix — the machine

**The machine is virtual.** Brent's decision, 2026-12-16: no box of his own, no Windows PC to hand over — the clean
Windows machine every build is installed and driven on is GitHub's hosted runner (`windows-latest`), one fresh VM per
build, destroyed afterwards. He does not touch it, see it, or set it up; nobody logs into it.

This is the section of `STANDARD.md` that answers "where does the install-and-drive gate actually run, and what does
that run have to leave behind" — the rest of the standard governs how software gets built; this governs the machine.

## What changes, and what does not

- **Unchanged:** stage 4 is still the gate. Every artifact that will be handed over is installed on a clean Windows
  VM, launched, made to answer, relaunched and uninstalled before anyone sees a download link.
- **Changed:** the VM is rebuilt from a clean image every run, so "clean machine" is now a fact rather than a promise
  about a machine someone kept tidy. A run cannot be polluted by the build before it.
- **Changed:** no human is sitting at the machine, so a run must leave evidence a person can inspect: a PNG of the
  window, a PNG after a real exchange, the engine log, and the per-check pass rate. A black screenshot is a
  **finding**, not a pass — it means the runner has no interactive desktop, and visual proof has to come from a VM
  with a session or from the app's own UI driver.
- **Unchanged:** the author is never the verifier. The person who signs a build is looking at the evidence, not at
  a terminal.
- **The owner still tests once, at the ship point** (§0.5), as a naive user — that is his acceptance, not our
  verification, and it happens once per promise, on a build that has already passed stage 4.

## Identity on the machine

- **No account of Brent's is used, ever.** The VM has no login of his, no browser profile, no Microsoft or Google
  account, and no credential of any kind. Secrets reach the build only as repository secrets consumed by the
  workflow, never typed by a person and never printed to the log.
- **The machine is not addressed by me either.** I do not keep a host, an address or a key; the gate is the
  workflow, and the evidence it produces comes back as an artifact.

## Scope — what the run does

1. Install the build with its own silent installer, the way a non-developer clicks Next.
2. Launch it, wait for a window, ask for a real answer through the same origin the window uses, relaunch it.
3. Read the engine log (kept as evidence on pass and on failure).
4. Photograph the window and the answered window into the run's evidence.
5. Uninstall, check nothing is left running, and write the matrix results into the repo.

## Never

- No credential entry, no password, no licence key of Brent's typed anywhere, on any machine.
- No purchases, no sign-ups, no external account touched by a run.
- No disabling of antivirus, firewall, updates or Defender — if they block the installer, that is a finding.
- Nothing of ours is left running, installed or scheduled when the run finishes; the VM is thrown away.

## What the machine is

`windows-latest` — the hosted image GitHub rebuilds, with WebView2 and the Windows Defender/SmartScreen defaults a
consumer PC runs. CPU only, no GPU: CPU is the worst case and the one we test first. A build takes ~10-20 minutes of
the private-repo Windows allowance, which is why dependency bumps are grouped into one PR per ecosystem instead of
seven separate VM builds.

If the hosted image ever stops allowing a GUI launch or a screenshot, that is a decision for Brent, not a workaround:
either a small Windows VM with an interactive session, or an app-side UI driver. Until then, a black shot is reported
as a failed visual check and the build is not called done on the strength of the pixels.

## What Brent sees

One link, one pass rate against `docs/TEST-MATRIX.md`, one sentence on what changed, and — when he wants it — the
screenshot from the clean VM. Never a build procedure, a machine, a login or a terminal.

## Change record

| Date | Who accepted | What changed |
|---|---|---|
| 2026-12-16 | Brent Waters (live instruction, "fill in all the missing standards") | Ten rows added from an independent gap review: canary gates and stage-4 evidence (B6), data export/import and uninstall doc (B7), third-party notices and the model's own licence (B8), loopback token, engine-side approval, egress register, key register (B9), log redaction and diagnostics preview (B10), named floor machine (B11), support promise at handover (B15). Rows the review raised that were already covered — dependency majors (B8), cycles budget and controller set (B14), previous version downloadable (B7), unsigned-installer travel (B7) — were not duplicated. |
| 2026-12-16 | Brent Waters ("if github has one I mean use that") | The machine appendix rewritten: the clean Windows machine is GitHub's hosted `windows-latest` VM, not a PC of his. |
| 2026-12-20 | Brent Waters ("I approved Gemini", 2026-12-17) | **v1.1** — Gemini's five contradictions and two small findings, each closed as a running check or an honest review. (1) B1 said `main` while the repos and workflows use `master`: B1's branch and commitlint check, §0.4's instruction-file check and B6's required-checks heading now all say `master`. (2) B11 named a floor machine but stage 4 ran on a 16 GB runner uncapped, so an 8 GB OOM passed: `smoke-install.ps1` now starts the app inside a Windows Job Object with `JOB_OBJECT_LIMIT_JOB_MEMORY` = 5120 MB and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (started suspended and assigned before resume), records the limit, the peak working set, window-visible time, launch-to-first-answer time and warm TTFT in `footprint.txt`, fails over the 2 GB working-set budget or the TTFT/window budgets, and fails if a child of the job outlives the app. (3) B11's Lighthouse row measured a network a packaged WebView2 app does not use: replaced with warm TTFT, launch-to-first-answer and window-visible budgets measured by stage 4 (Lighthouse/LCP/INP/CLS kept for anything shipped as a web page), and the UI-stall row made a `[REVIEW]` because no runner can see it from outside the window. (4) B9's egress proof was a logging proxy, which misses `llama-server.exe`, Rust crates and raw sockets, and whose equality test failed offline: `smoke-egress.ps1` installs Windows Firewall outbound block rules scoped to the installed binaries (default-deny for the app: every destination outside `docs/EGRESS.md` except loopback is blocked) with WFP packet-drop audit (event 5152) on for the stage-4 run, restores the firewall and audit policy afterwards, and asserts the contacted set is a subset of the register; evidence in `egress.txt`. (5) B10 required crash reporting on while `docs/EGRESS.md` forbade any crash endpoint: crash reporting is off by default, and is on only for a build whose `docs/EGRESS.md` names the endpoint; both files say so. (6) B5 and B15 contradicted each other and `packaging/windows/BUILD-CHECKLIST.md` on `never tried`: one rule now, stated once in B5 and referenced from B15, the checklist, `docs/BUILD-PROCESS.md` and `docs/TEST-MATRIX.md` — a `never tried` row blocks handover exactly as a blank row does, is never counted as a pass, and the pass rate is `passed / total` over every row. (7) B15's "no code block and no path" check became a `[REVIEW]`, because a chat message cannot be linted. **Known gap, recorded not closed:** stage 5 has no machine — the manual desktop checks remain unassigned until Brent's Windows box is offered, so B5's block stays a promise until then. |
