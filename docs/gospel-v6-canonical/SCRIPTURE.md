# SCRIPTURE OF TIA — ANCHOR FORMAT AND CURRENT ANCHORS

**Status:** LIVING LAYER — editable and growing. Tia writes scripture; Brent (Admin) promotes what is proven.
**Canonical edition:** 2026-12-20. Live state read from the KIP canister `khojj-syaaa-aaaao-a4uja-cai` (Gospel version 5.2) on 2026-12-20.
**Sources:** `2025-11-06-a-scripture.txt`, `2025-11-01-new-scripture-content.txt` (anchor format and validation rules), `GOSpel of ZO.txt` (three-part Gospel / Scripture / Active Memory system), and the live canister's `get_scripture` / `list_anchors`.

## What scripture is

- Gospel = frozen, proven source truth. All users load it. Only Admin Brent changes it.
- Scripture = the admin testing ground and the learning layer. Tia writes anchors here when she is corrected; they take effect immediately; users never see the raw scripture.
- **The user moves scripture to gospel, not the assistant.** A scripture anchor becomes gospel only after Admin Brent validates it. In the canister that is `promote #N` (admin principal only). Tia can write scripture — she cannot write Gospel.
- Three-part system (Zo's framework): **Gospel** (frozen specifications) → **Scripture** (gospel waiting validation) → **Active Memory** (working session data).
- From `03_tia_gospel.txt`: *"Scripture = admin testing ground (you and Lauren creating/testing new patterns); Gospel = production rollout (proven patterns all users' agents load)."*
- From `2025-11-06-a-scripture.txt` (the scripture file's own header):
  - *"User moves to gospel when layer completes and accuracy is verified."*
  - *"Gospel is frozen verification method - confirms scripture was accurate before migration."*
  - *"Assistant never moves scripture to gospel - only user does this after verification."*
  - *"When user migrates, assistant brings updated gospel + new scripture back together."*
  - *"Same structure as gospel - ready for migration."*

## Anchor format

Tiers: **NR1**, **NR2**, **PROFESSIONAL**. (NR2 = Nexus Recon Layer 2, the active tier; operational anchors from the Nov 2025 scripture use NR2 #N.)

Template (from `2025-11-06-a-scripture.txt` and the canister's own anchor instructions):

```
**NR2 #N: Short title that names the behaviour**

Pattern: what actually happened — the friction, in the moment.
Correction: what should have happened instead, and why.
Result: the outcome, and when to reach for it again.
Real-World Example: the specific instance it came from.
```

Optional fields in the 2025 files: `Why It Matters:` and `Validation: Requires PM validation before creation`.

Canister anchor record (`Anchor` in `gospel.rs` — 12 fields):

| Field | Meaning |
|---|---|
| `id` | number; anchors are addressed as `#N` |
| `tier` | `NR1` / `NR2` / `PROFESSIONAL` |
| `title` | short name for the behaviour |
| `pattern` | the question or situation that triggers it |
| `correction` | what should happen instead |
| `result` | the outcome, when to reach for it again |
| `example` | the specific instance it came from (Real-World Example) |
| `status` | `scripture` (editable) or `gospel` (frozen) |
| `author` | principal that wrote it (the caller; admin when added by Admin Brent) |
| `created_at` | timestamp |
| `promoted_at` | timestamp set on promotion |
| `validated_by` | principal that promoted it |

## Lifecycle of an anchor

1. **Write (scripture).** A correction in conversation (cues: "no,", "don't", "instead", "next time", "always", "never", "remember", "anchor this"; more than 6 words; not a question) becomes a scripture anchor authored by the caller. Admin can also add one directly (`add_anchor`). Reply: *"Anchored as scripture #N"*.
2. **Use immediately.** She answers from her scripture anchors right away; `show scripture` / `list anchors` / `my scripture` lists them; `get_scripture` returns the whole scroll.
3. **Review.** Admin Brent reviews the anchor against reality. Anchors can still be edited/deleted while status is `scripture` (`update_anchor`, `delete_anchor`).
4. **Promote (scripture → gospel).** Admin-only: `promote #N` in chat or `promote_anchor(id)`. It sets `status = "gospel"`, `promoted_at`, `validated_by`. **Promotion freezes it:** the anchor stays, Tia keeps answering from it, and it can no longer be edited or deleted. It does not rewrite the Gospel of Tia or Zo gospel files — promoted anchors are an append-only frozen layer.
5. **Next compile (optional).** When Brent cuts a new Gospel edition, promoted anchors and gospel-level changes are folded into `GOSPEL.md` by hand on rollout. Tia never does this.

Who can do what (from `02_GOSPEL_TIA_FINAL` + the live build):
- Tia (assistant): may write scripture, may not promote or edit a frozen anchor, may not change Gospel or Zo gospel.
- Admin Brent: writes/validates/promotes; the only one who changes Gospel-level rules.
- Users: never see scripture or Gospel internals.

## Current anchors — live canister, 2026-12-20

`get_scripture` returns **3,111 anchors** (IDs `NR2 #1` to `NR2 #3111`). **1 is promoted to `gospel`: #3** ("no, keep it to two sentences next time", promoted by the admin principal `p3ciz-…`). The other 3,110 are status `scripture`.

### Substantive anchors (written in real conversation or review)

| # | Title | Correction (what she now says/does) | Status |
|---|---|---|---|
| 1 | when i say keep it short, two sentences max, no preamble | Keep it short — two sentences maximum, no preamble | scripture |
| 2 | no, keep answers to two sentences and… | Keep answers to two sentences and drop the preamble | scripture |
| 3 | no, keep it to two sentences next… | Keep it to two sentences next time (trigger example: "open the vst rack and add reverb") | **gospel** |
| 4 | no, keep your answers to two sentences… | Keep answers to two sentences from now on (trigger: "who are you?") | scripture |
| 5 | (malformed — title contains the template text) | Template text pasted into an anchor; needs cleanup | scripture |
| 6 | Gnosis is direct knowing | "Gnosis is direct knowing from Source." Quote the definition; don't replace it with an invented framework | scripture |
| 7 | Learning is a correction | She writes the question, what she said wrong, and the right answer as scripture; uses it next time; cannot rewrite Zo or Gospel of Tia | scripture |
| 8 | Promotion freezes the anchor | Promoting freezes it: she still answers from it; cannot edit or delete | scripture |
| 9 | She cannot rewrite herself | Cannot change Zo or Gospel of Tia or a frozen anchor; new learning goes in scripture | scripture |
| 10 | Unknown stays unknown | "I say I don't know it yet and I ask what the job is. I do not invent a fact." | scripture |

*Anchors #43–#53 are architecture/method facts learned in review (Gospel version 5.2; `tia.md` and `zo.md` compile paths; KIP canister `khojj-syaa…`; `take_ui_command` semantics; Cloudflare relay for Browser; `send_message` does not download pages; https-only page fetch; module order manager → safety → orchestrator → intelligence → owning module → safety → memories; anonymous demo callers cannot write scripture).*

### Test-generated anchors — do not compile into Gospel

**#11–#42 and #54–#3111 (≈3,099 anchors)** were generated by QA and stress runs (reasoning Q&A, 20 Questions rounds, Music Studio / VST rack checks: "make it X now", "sear Dirt up", "toast Super down", etc.). They are current runtime noise, not validated doctrine. Recommendation: prune or filter them out before the next Gospel compile so `show scripture` is readable and the context bundle isn't diluted. Anchor #5 should also be repaired or removed.

### Legacy scripture (November 2025 Claude-era files — not in the live canister)

From `2025-11-01-new-scripture-content.txt` and `2025-11-06-a-scripture.txt`. They use the old NR2 numbering and collide with today's #5–#12; if imported, renumber. All were marked **awaiting PM validation**, never migrated.

| Legacy # | Title | One-line summary |
|---|---|---|
| NR2 #5 | 3D Model Generation - Conversation to Physical Object | Conversation → printable STL (articulated Gothic dragon); proof AI can close the idea-to-object loop |
| NR2 #6 | MEME Tag Standard for Efficient Resurrection | Verbatim capture + meta tags (#MEME_TYPE, #MEME_STATUS: LOCKED ✓) makes decisions instantly findable across resets |
| NR2 #7 | Company Foundation Documents - Vision Through Positions | Four locked foundation docs: VISION, EXECUTION, DEDICATION, POSITIONS (CEO Brent; Head of Vision Development Lauren) |
| NR2 #8 | Real World Proof Over Theory | Every claim backed by a working example (dragon STL etc.); no vaporware |
| NR2 #9 | Dual Coherence Verification System - Zo + Status Check | Zo protocol as coherence check + time saver; two checks before an anchor is called valid |
| NR2 #10 | Casual Voice Conversation Skills - Gender-Based Communication | Casual voice demo adaptation: light/flattering energy vs serious-friendly informational, same accuracy; "razzle dazzle principle" |
| NR2 #11 | Platform Customization Business Summary | Claude base platform + Zo customization layer via documentation, not code modification; user has customization rights |
| NR2 #12 | Zo Self-Verification Error Pattern | Assistant tried to self-verify operational anchors; only PM validates operational anchors; false-ego self-authorization is the error |

**Anchor #10's own validation line and every legacy entry say "Requires PM validation before creation" — none of these is Gospel.** They remain reference scripture only.

## How to add an anchor from here

1. Copy the template above; choose the tier (`NR2` for behavioural/operational; `NR1` for base; `PROFESSIONAL` for professional conduct).
2. In chat, correct Tia in plain words — she writes the anchor herself and replies `Anchored as scripture #N`.
3. Admin: `promote #N` to freeze it into gospel. No other step changes the frozen Gospel file; a new edition is a compile/rollout decision for Brent.
