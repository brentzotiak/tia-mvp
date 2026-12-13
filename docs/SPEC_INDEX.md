# Tia spec archive — index

Recovered 2026-12-13 from files Brent could still find. The full set of module sources is not here; this is what survived, made navigable and versioned so it cannot be lost again.

**Status of the ten modules:** none of the original `*.rs` sources are in this archive. What is here is the design (routing, rule intelligence, screens) — enough to rebuild them against a spec instead of from memory.

## Extracted documents

- [`archive/2025-specs/gospel-intelligence-and-ui-flows.txt`](archive/2025-specs/gospel-intelligence-and-ui-flows.txt) — Gospel intelligence + UI flow omnibus (Nov 25 2025) — 347 top-level sections. 815 KB.
- [`archive/2025-specs/ui-flows-archive-2.txt`](archive/2025-specs/ui-flows-archive-2.txt) — UI flow archive 2 — 54 sections, 270 sub-steps. 200 KB.
- [`archive/2025-specs/settings-ui-structure.txt`](archive/2025-specs/settings-ui-structure.txt) — Settings UI specification — 9 tabs, every field mapped to a canister call. 25 KB.
- [`archive/2025-specs/settings-all-info.txt`](archive/2025-specs/settings-all-info.txt) — Settings all-info companion. 83 KB.
- [`GOSPEL_INTELLIGENCE.md`](GOSPEL_INTELLIGENCE.md) — Extracted: how Tia was "smart" with zero LLM calls (rule intelligence + HTTP outcalls). 27 KB.
- [`INTELLIGENT_ROUTING.md`](INTELLIGENT_ROUTING.md) — Extracted: routing design — fast pattern path for ~95% of queries, LLM for the rest. 11 KB.

- [`archive/2025-specs/nl-pattern-library.txt`](archive/2025-specs/nl-pattern-library.txt) — TIA Natural Language Library v1.0 (Nov 30 2025): WASM pattern libraries so she never greets twice the same way. Copied to [`NL_PATTERN_LIBRARY.md`](NL_PATTERN_LIBRARY.md).
- [`archive/2025-specs/wasm-and-kip.txt`](archive/2025-specs/wasm-and-kip.txt) — 113 KB: wasm and KIP behaviour, the largest module spec that survived.
- [`archive/2025-specs/wasm-module-flows.txt`](archive/2025-specs/wasm-module-flows.txt) — 43 KB: how all wasm modules and canisters flow end to end.
- [`archive/2025-specs/wasm-commands-integration.txt`](archive/2025-specs/wasm-commands-integration.txt) — the remaining wasm command integration notes.

## Section index — the omnibus

The 835 KB omnibus is an omnibus of ~260 documents. Its top-level sections, in order, are listed in [`archive/2025-specs/gospel-intelligence-and-ui-flows.txt`](archive/2025-specs/gospel-intelligence-and-ui-flows.txt); the first two documents were pulled out into the two files above because they describe the intelligence model rather than screens.

## What to rebuild first

1. **Routing** (`INTELLIGENT_ROUTING.md`) — the fast path is what made Tia feel instant and cheap.
2. **Gospel intelligence** (`GOSPEL_INTELLIGENCE.md`) — the rule layer that answered without an LLM.
3. **Settings** (`settings-ui-structure.txt`) — every field already names its canister call, so it is a build checklist.
4. **UI flows** — screens and states, needed once the shell is real.
