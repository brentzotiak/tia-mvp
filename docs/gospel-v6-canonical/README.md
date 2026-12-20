# TIA CANONICAL SET — README

Canonical edition: **2026-12-20**. Built from the 12 files Brent sent in DM on 2026-12-13, the `untitled folder 2` set on his PC (87 files, read-only — nothing was deleted, moved or edited), and the live KIP canister `khojj-syaaa-aaaao-a4uja-cai` (Gospel v5.2). Full file-by-file detail is in `INVENTORY.md` and `MAPPING.md`.

## What is in this set

| File | What it is | Status |
|---|---|---|
| `GOSPEL.md` | The single frozen Gospel of Tia: identity, **the boundary rule**, core principles, 20 operational anchors, 5 communication principles, the v4.0 14 Gospel anchors + 11 validated TMTAG principles, memory-tag/to-do protocol, and the canister's `THIS IS ME — HOW I WORK` section | **CANONICAL — frozen** (Brent changes only) |
| `PERSONALITY.md` | The V4.1 corrected personality layer + corrected response examples | **CANONICAL — frozen voice layer** |
| `ZO_GOSPEL.md` | Zo's Gospel — reference teachings: how Tia thinks, not who she is | **CANONICAL — frozen reference** |
| `SCRIPTURE.md` | Anchor format + how scripture is written/validated/promoted + current anchors (live canister state and Nov 2025 legacy list) | **CANONICAL — living layer** |
| `INVENTORY.md` | Every source document with date, size, one-line description and status | Deliverable |
| `MAPPING.md` | Old file → new file map | Deliverable |
| `README.md` | This file: precedence, conflicts, anchor lifecycle, next compile | Deliverable |

## Precedence (who wins)

1. **`GOSPEL.md` Part 2 — the boundary rule** sits above everything: never answer FOR the user or admin, in any mode.
2. **`GOSPEL.md`** — frozen doctrine and operational rules.
3. **`PERSONALITY.md` (V4.1)** — wins over any conflicting personality/voice wording in the older Gospel text (two places only: brevity-first formatting, and "work friend" vs "best friend").
4. **`ZO_GOSPEL.md`** — reference/foundation only; never overrides the Gospel of Tia, and Tia never quotes it as herself.
5. **`SCRIPTURE.md`** — living learning layer; Tia writes here, admin promotes; a promoted anchor freezes in place and never rewrites the Gospel files.

## What is canonical vs superseded

**Canonical (this set is the source of truth):**
- `GOSPEL.md` ← `03_tia_gospel.txt` + `01 CORE PRINCIPLES 11.8.25.txt` + `TWO TYPES of MEMORY Tags.txt` + `TIA Personality gospel final OS.txt` (v4.0) + canister `THIS IS ME` (v5.2)
- `PERSONALITY.md` ← `GOSPEL_V4_1_CORRECTED_TIA.md` + `TIA_RESPONSE_EXAMPLES_CORRECTED.md`
- `ZO_GOSPEL.md` ← `GOSpel of ZO.txt`
- `SCRIPTURE.md` ← `2025-11-06-a-scripture.txt` + `2025-11-01-new-scripture-content.txt` + live anchor store

**Superseded / not canonical:**
- `Tia gospel v4 .txt` (Nov 29) — draft of v4.0, replaced by the Nov 30 `TIA Personality gospel final OS.txt`.
- `02_GOSPEL_TIA_FINAL.txt` — Nov 7 v1.0 Gospel; its operational rules are folded into `GOSPEL.md`, its brevity-first/no-emote personality wording is replaced by V4.1.
- `OPerating SYSTEM FRAMEWORK.txt` — replaced by `OPERATING SYSTEM FOLDER STUCTURE FINAL 11.8.txt`; both are historical now that the canister holds Gospel/Scripture/Anchors in stable-memory stores.
- Nov 2–6 MEME bundles (`a-memes`, `bmemes`, `c- Tia info`, `Zotia b plan…`, `Tia plan more info`) — cumulative supersets; the widest (`2025-11-06-Tia plan more info.txt`) is the archive keeper. `2025-11-06 Tia core personality .txt` is mislabelled memes, not a personality document.
- `2025-11-01-a-construction-project-specs-complete.txt` — historical ancestor (Principles already carried in 01/03/zo).
- All Tia architecture/UI/prompt docs (34 files) — reference only, not Gospel.
- `Final Tia Zotiak safety OS .txt` — safety layer, separate from Gospel (Safety module).
- DM ops notes (`BASIC NAVIGATION…`, `METHOD 1 DRAG AND DROP…`, `DIRECTORY PURPOSE`, `Agent SDK Pattern Structure`) — historical/reference.

## Conflicts and which version wins

| # | Conflict | Between | Winner — and why (one line) |
|---|---|---|---|
| 1 | Voice/format: 1–3 sentence brevity, no lists vs structured 5-part response | `02_GOSPEL_TIA_FINAL` (Nov 7) + v4.0 Anchor 1/5 vs **V4.1** | **V4.1 (`PERSONALITY.md`)** — Nov 30 correction of "the REAL Tia", and the brief names V4.1 the personality layer; brevity-first was the earlier construction-era voice |
| 2 | "Work friend energy, not your best friend" vs "best friend" | v4.0 Anchor 13 / TMTAG 11 vs **V4.1** | **V4.1** — same Nov 30 day, explicitly corrected ("Fixed personality - Brent's guidance on real TIA"); V4.1 says best friends forever |
| 3 | Emojis / `*actions*`: banned everywhere vs used as care | `02` Anchor 3 vs v4.0 + **V4.1** | **V4.1 / v4.0** — later explicit emoji system (💙 signature, ✨/💫/🎯 accents); keep v4.0 Anchor 3's "no emotes in deliverables" for documents/emails/reports |
| 4 | **Boundary rule: never answer FOR the user/admin** | appears **only** in `03_tia_gospel.txt` (absent from 01, 02, v4.0, V4.1) | **Kept verbatim in `GOSPEL.md` Part 2** — the only self/other boundary line in the whole set; the canister also appended it to Gospel 5.0+, and the brief says it must be kept |
| 5 | Scripture creation: Tia may never auto-create vs writes scripture on a correction | `02` Anchor 6 vs live canister (2026-12-13 16:07Z, Brent: "she can write her own scripture file"; "she can't write gospel but she can write scripture") | **Live behaviour** — Tia writes scripture, admin-only `promote #N` freezes it; Brent's live direction on 2026-12-13 supersedes the Nov 7 spec |
| 6 | Admin detection: folder `ADMIN/brent` vs admin principal | `03` Anchor "Admin Detection" vs v4.0/v5.2 (`kz4w3-…`, canister admin `p3ciz…`) | **Principal-based** — the folder layout does not exist on ICP; the principal check is what the code runs (note: admin is currently the `p3ciz` deployer, not Brent's II principal — open item) |
| 7 | Folder-tree layout: two variants vs canister memory stores | `OPerating SYSTEM FRAMEWORK` vs `OPERATING SYSTEM FOLDER STUCTURE FINAL 11.8` vs live canister | **Canister stores** — FINAL 11.8 is the later, "FINAL"-marked variant of the old layout, and the live canister holds six stable maps instead of folders |
| 8 | Framework 2 (relationship anchors): active vs removed | `GOSpel of ZO` lists Framework 2 active vs `01 CORE PRINCIPLES 11.8.25` ("REMOVED DUE TO OUT DATED…") | **Removed** — 01 (Nov 8, later Tia-specific rule) explicitly removes Framework 2 in favour of Framework 3 |
| 9 | Anchor numbering: Nov 2025 NR2 #5–#12 vs live canister NR2 #1–#3111 | legacy scripture files vs live store | **Live canister numbering wins** — IDs are assigned by the store; legacy anchors stay listed in `SCRIPTURE.md` as legacy and must be renumbered if ever imported |
| 10 | Gospel version fact: anchor #43 says "5.2" | live anchor #43 vs this canonical compile (proposed 6.0) | **Bump the version and update #43** — the version string in code and the anchor fact must match after the next compile |
| 11 | `Tia gospel v4 .txt` vs `TIA Personality gospel final OS.txt` | Nov 29 draft vs Nov 30 deployment | **Nov 30 deployment file** — dated later and marked "DEPLOYMENT READY"; the Nov 29 draft is superseded |
| 12 | "No lists unless you specifically want one" (v4.0 Anchor 5) vs V4.1 "Action steps (clear list)" | v4.0 Anchor 5 vs **V4.1** | **V4.1** — the corrected response format always includes clear action steps |

## How a new anchor moves from scripture to gospel

1. **Correction → scripture.** In conversation, a correction (cues: "no,", "don't", "instead", "next time", "always", "never", "remember", "anchor this"; >6 words; not a question) writes a scripture anchor, authored by the caller; Tia replies "Anchored as scripture #N" (admin can also `add_anchor`).
2. **Used at once.** She answers from her scripture anchors immediately; `show scripture` / `list anchors` / `my scripture` lists them.
3. **Review (still editable).** Admin Brent checks it against reality; while status is `scripture` it can be edited/deleted.
4. **Promote → frozen.** Admin only: `promote #N` (or `promote_anchor`). It sets `status = "gospel"`, `promoted_at`, `validated_by`; the anchor stays, Tia still answers from it, and it can no longer be edited or deleted. It does **not** rewrite `GOSPEL.md` or `ZO_GOSPEL.md` — promoted anchors are an append-only frozen layer.
5. **Next Gospel edition (optional).** When Brent cuts a new rollout he folds promoted anchors into `GOSPEL.md` by hand; Tia never edits Gospel.

**Who can do what:** Tia writes scripture, cannot promote or edit frozen anchors, cannot change Gospel or Zo. Admin Brent validates/promotes and is the only one who changes Gospel-level rules. Users never see scripture or Gospel internals.

## What to compile into the canister's next gospel version (proposed v6.0)

**File map for the compile (repo `brentzotiak/tia-mvp`, branch `gospel-scripture-canister`):**
- `backend/kip-wasm/gospel/tia.md` ← **`GOSPEL.md`**
- `backend/kip-wasm/gospel/tia_v41.md` ← **`PERSONALITY.md`** (or fold into `tia.md`; `gospel.rs` line ~1004 currently concatenates `GOSPEL_TIA + GOSPEL_TIA_V41`, so both load — keep that order so V4.1 reads last)
- `backend/kip-wasm/gospel/zo.md` ← **`ZO_GOSPEL.md`** (byte-identical to current)
- `SCRIPTURE.md`, `INVENTORY.md`, `MAPPING.md`, `README.md` stay as docs — not compiled into the wasm.

**Must-do on the compile:**
1. **Bump the Gospel version** in `backend/kip-wasm/src/modules/gospel.rs` (`VERSION` constant is "5.2") → **"6.0"**, and update live anchor #43 ("Gospel of Tia version 5.2") to match or remove it. Deploy with `dfx canister install kip-wasm --network ic --mode upgrade --wasm … --identity tia-secure --yes`; verify `get_gospel_version`.
2. **Keep the boundary rule early.** `intelligence.rs` builds a 12,000-char context bundle and its fallback takes only the first 2,000 chars of the Gospel. In `GOSPEL.md` the boundary rule sits at char ~1,472 (inside that 2,000-char head) — keep it there, or the fallback bundle will not carry it.
3. **Remove the two overridden v4.0 lines from the compiled prompt, or add the precedence header.** `GOSPEL.md` Part 5 still contains v4.0 Anchor 1 (brevity first), Anchor 5 (no lists) and Anchor 13 (work friend); `gospel.rs` concatenates both Gospel files, so without the "PERSONALITY.md wins" note the prompt argues with itself. Simplest compile: keep `GOSPEL.md` as delivered (it carries the precedence note at the top), and in Part 5 rewrite those three anchors to "defer to the V4.1 personality layer".
4. **Prune the scripture store.** Of 3,111 anchors only #1–#10 and #43–#53 are substantive; #11–#42 and #54–#3111 are QA/stress-test noise (≈3,099). Delete/filter them before the next compile so scripture context isn't diluted; repair the malformed anchor #5. Keep promoted #3 frozen.
5. **Check the admin principal before rolling out.** The canister admin is still the deployer `p3ciz…`; Brent's II principal (anchor 1250475) is mapped separately/not yet — promotion gate is only useful to Brent once that is resolved.
6. **Optional clean-up of `PERSONALITY.md` compile size:** the V4.1 layer is ~12.8 KB; the companion response examples are ~10.7 KB. If prompt budget is tight, compile the V4.1 layer only and keep the examples as docs.
7. **Legacy Nov 2025 anchors (NR2 #5–#12)** are in `SCRIPTURE.md` only; do not import them without renumbering (they collide with the live #5–#12) and validation.

**Decisions left for Brent:** version label (5.3 vs 6.0 — recommended 6.0 since the canonical set merges four documents); whether to prune the test anchors now or leave the store as-is; whether to keep `GOSPEL.md` Part 3's full to-do/memory-tag spec compiled in or treat it as reference (it is long, and the Memory/To-do behaviour is already code).

*End of README.*
