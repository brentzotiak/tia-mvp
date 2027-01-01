# Reference — everything we pulled out of Claude, and which part to trust

Tia was specified in Claude before a line of this repo existed: a construction-assistant spec, then
UI flows, a natural-language library, a settings spec and eight skill definitions. Those files are
here, in the repo, because a spec you have to go hunting for is a spec that gets ignored.

**Read in this order if you are new:**

1. `docs/BUGS.md` — what is broken today, with repro.
2. `AGENTS.md` — build, test, deploy, and the traps.
3. `docs/PLAN.md` — the order of work and Brent's thesis for her.
4. `docs/ARCHITECTURE_FINAL_2026-12-13.md` — the ten-module design the code now follows.
5. Whatever this page points at for the area you are touching.

## Current truth (these win over any spec below)

| Path | What it is |
|---|---|
| `backend/kip-wasm/src/` | The code that actually runs. Behaviour questions are answered here, not in a spec. |
| `backend/kip-wasm/gospel/tia.md`, `tia_v41.md`, `zo.md` | The Gospel: her voice, principles and anchors. **Frozen content** — included at build time, never edited to change behaviour. |
| `docs/ARCHITECTURE_FINAL_2026-12-13.md` | The ten-module architecture the canister implements (pipeline, stores, seams). |
| `docs/PLAN.md` | Where the work stands and what is next, with the rules the build follows. |
| `docs/QA_STATUS.md` | What a real click-through QA pass found, and what "verified" meant. |
| `docs/CHARM-OS.md` | Brent's CharmOS text: the voice reference Haiku scores Tia's chat replies against. Does not change the Gospel. |
| `docs/MODULE_BUILD_STATUS.md` | Per-module evidence and the gaps left in each. |
| `docs/COMMUNITY-NOTES.md` | Short checked notes for posting about Tia on the ICP forum and Reddit; newest first. |
| `skills/README.md` + `skills/*/SKILL.md` | The eight skill definitions from Claude, and how `skills.rs` is meant to load them. |

## The Claude-era specs (`docs/archive/2025-specs/`)

| File | What it is | Still authoritative? |
|---|---|---|
| `gospel-intelligence-and-ui-flows.txt` (835 KB) | How Tia was "smart" without an LLM: the Gospel-intelligence design, UI flows, the three-layer responder | Design intent yes; the concrete command names have moved on. Read with `orchestrator.rs` open. |
| `ui-flows-archive-2.txt` (206 KB) | The full UI navigation skill — every screen, what a click does | Partly. Good for intent and naming; the app is the truth now. |
| `wasm-and-kip.txt` (116 KB) | Complete UI flow against the ICP actor model, written for Opus review | Architecture intent; superseded by `ARCHITECTURE_FINAL_2026-12-13.md`. |
| `wasm-module-flows.txt` (44 KB) | UI flows mapped onto the three-canister split | Same. |
| `nl-pattern-library.txt` (23 KB) | The natural-language pattern library (WASM pattern matching) | **Yes** — `orchestrator.rs` and `NL_PATTERN_LIBRARY.md` come from this. Use it to add cues. |
| `settings-all-info.txt` (85 KB) | Settings + Software Center hub, from the archive plus Brent's clarification | **Yes** for what Settings must contain. |
| `settings-ui-structure.txt` (26 KB) | Settings UI, marked FINAL by Brent | **Yes** for layout and sections. |
| `wasm-commands-integration.txt` (3 KB) | A correction the architecture was missing: where commands live in the ICP split | Short, read it whole. |

## The original spec suite (`docs/reference/claude-2025-11/`)

| File | What it is |
|---|---|
| `2025-11-01-a-construction-project-specs-complete.txt` (75 KB) | The first complete specification (a construction-assistant version of the same product): the three-part Gospel/Scripture/Active Memory system, operational anchors, formatting standards. Ancestor of `tia.md` and of Rescue Desk. |

## Where the rest of the Claude material lives (not in git, on purpose)

`~/agent-state/workspace/claude-export-2025-12/` holds Brent's full Claude export — `projects`,
`conversations`, `reflections` zips, 29 MB compressed. The *specs* are extracted into this repo; the
raw conversations are not, because a chat log is not a reference. If something is missing here, the
project's own document is the one to re-extract:

```bash
mkdir -p /tmp/cl && unzip -o -q ~/agent-state/workspace/claude-export-2025-12/projects-000.zip -d /tmp/cl
python3 -c "import json,glob; d=json.load(open(glob.glob('/tmp/cl/projects/*.json')[0])); print(d['name']); [print(len(x['content']), x['filename']) for x in d['docs']]"
```

## Two other places material hides

- `docs/legacy/live-bundle-2026-12-13/` — the bundle that was live on `or2rw` before the repo app
  replaced it. Use it only to answer "what did the old one do".
- `bridge/` — the retired Flask/OpenAI bridge from before ICP. Dead code, kept so old behaviour can be
  read. Nothing deploys it.
