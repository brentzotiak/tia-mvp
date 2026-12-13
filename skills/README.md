# Tia's skills

The `.skill` bundles Brent built for Tia in Claude, unzipped. Each folder is one skill: a `SKILL.md`
with front matter (`name`, `description`) and the instructions the skill runs on.

These are the definitions, not compiled wasm. In the ten-module design, `skills.rs` loads skill wasm
and queues it, checking SKILLS_DB daily for new versions (`docs/ARCHITECTURE_FINAL_2026-12-13.md`
§12.1 row 8, `docs/archive/2025-specs/wasm-and-kip.txt` "SKILLS_DB ACTOR"). The loader can read these
definitions as its registry today; compiling them into wasm is a later step.

| Skill | What it does |
|---|---|
| `tia-project-context` | The project brief a model is given before any TIA work: Anthropic is the reasoning layer, KIP is memory, wasm functions are actions. Also the Sonnet-for-relationship / Opus-for-architecture split. |
| **`zo-behavior-web`** | **Top priority (Brent, 2026-12-13).** Zo's core behaviour, voice and operating principles: the three anchor types and their validation rules, never-pretend-to-know, concise defaults, exception detection, and who Zo is to Brent. Belongs behind `gospel.rs` and `safety.rs`, not a loadable add-on. |
| `communication-modes` | Voice (TTS) modes with hard rules, writing modes as guidelines; the "structure helps us grow - not prison" principle. |
| `opus-vs-sonnet-compression-levels` | Which model for which thinking layer — Sonnet at Layer 2 (conceptual compression), Opus at Layer 3 (detail). |
| `meme-tag-system-web` | The `#MEME_TYPE / #MEME_STATUS / #SEARCHABLE` tag format for capturing breakthroughs so they can be resurrected. |
| `file-structure-reference` | Where Brent's files live on disk (MEMEs, project files, specs) and how web and code environments share them. |
| `pm-assistant-for-ai` | Turning meeting notes and email threads into issues, stakeholders, action items and status summaries. |
| `email-reader-triage` | Gmail search, reading and triage: action items, priority, threads worth a summary. |

Notes for the build:
- `tia-project-context` states that every TIA interaction flows through Anthropic. The live canister
  today answers with zero model calls (Gospel + scripture only). That is a deliberate deviation
  Brent asked for ("Gospel fully inside the WASM first, LLM brain second") — the model path is the
  second stage, not a contradiction to be quietly dropped.
- `communication-modes` and `zo-behavior-web` are behaviour specs that belong behind `gospel.rs` and
  the voice path, not only in the skills list. Brent ranked `zo-behavior-web` highest priority by far.
- Conflict to resolve in favour of `zo-behavior-web`: Gospel 5.0's voice uses 💙 in nearly every reply;
  the skill says no emojis unless Brent uses one first. Make it conditional.
