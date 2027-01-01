# The Anchor Engine — a small mind instead of a big model

Brent: *"a super lightweight one, anchors and comprehension algos mixed with HTTP pulls for what it's
missing… build a new type of LLM"*. This is the honest version of that idea, what it can and cannot do,
and how to build it so we find out cheaply.

**One sentence:** an agent whose "weights" are a structured personal memory, whose "attention" is a
confidence gate, and whose "generation" is a small bank of response shapes — with a real model used only
for the tail it cannot reach.

---

## 0. The two hemispheres (Brent's framing, which is the right one)

Brent: *"right brain LLM, factual; left brain conversational, internet pulls… anchors and training, we
are mirroring human thought."* That is the architecture, and it is what dual-process cognition actually
looks like:

| | Left — anchors and pulls | Right — the model |
|---|---|---|
| What it is | memory, rules, judgement, the voice | language, reasoning, invention |
| Where it runs | **on-chain** (canister, stable memory) | off-chain (OpenRouter or a provider) |
| What it is good at | "you told me this in March", "quiet hours are 21:00", "that is the third text" | "put it kindly", "what would that cost", "write the message" |
| What it must never do | invent | be trusted with the truth |

They merge at one seam, and the merge has a direction: **the left side decides what is true, the right
side decides how to say it.** The model is handed anchors as context and never writes them; anything it
says that contradicts an anchor is dropped. That is how Ty (the on-chain half) merges with an existing
LLM: Ty is not a competitor to the model, it is the half the model is missing.

"Fully on-chain" therefore means: everything except the language model — and that is already most of her.
Memory, anchors, the Gospel, the gate, composition, files, games, and billing all live in canisters today.
The one thing a canister cannot do is think in language, and pretending otherwise is how the Ty idea goes
wrong.

---

## 1. Why this is not a toy, and not a replacement either

An LLM's competence is three things bundled together: knowledge, language, and reasoning. The bundle is
why it costs a datacentre. Tia and Rescue Desk need, in order: **personal knowledge** (who you are, what
a shop does, what was said last week), **house style** (her voice, compliance copy), and **a little
reasoning** (which question next, what does this text mean).

The first two are the majority of real use, and they do not need a model — they need memory that is
written down and said back well. That is what this engine is. Where it fails — open-ended reasoning,
unfamiliar topics, writing — it hands off, honestly, to a model.

The bet was **80% of turns answered without a model, and the 20% that need one flagged before they are
answered.** That 80/20 line is a design goal, not a measurement. `route_stats` used to count
`classify()`'s flag, so a turn marked Model still counted as model even when an anchor or a rule
answered it and the brain never spent. The counter now records who answered: rule or anchor when no
model call spent, model only when a brain call returned an answer. The live 19% figure will not move
until a later upgrade.

---

## 2. The five parts

```
        utterance
           │
     ┌─────▼─────┐   miss    ┌──────────┐
     │ 1 PARSE   │──────────▶│ 5 MODEL  │  (optional, off-chain)
     │ intents + │           │ tail only │
     │ slots     │           └──────────┘
     └─────┬─────┘
           │ intent + slots
     ┌─────▼─────┐  low conf  ┌──────────────┐
     │ 2 GATE    │───────────▶│ 3 PULL       │  search / API / page
     │ anchors?  │            │ then re-gate │
     └─────┬─────┘            └──────┬───────┘
           │ answer                   │ facts
     ┌─────▼──────────────────────────▼─────┐
     │ 4 COMPOSE — shape + voice + provenance│
     └───────────────┬───────────────────────┘
                     ▼
            answer  +  a new anchor, sometimes
```

### 1. Parse — comprehension, not general NLU

Per domain, a grammar: intents, slots, and the words that fill them. Rescue Desk already has this
(`extract.py`, the ladder); Tia has it in `orchestrator.rs`. What is missing is a **general fallback
parse** for sentences the grammar misses: n-gram overlap against the anchor keys, plural/number
normalisation, pronoun carry-over from the last turn ("what about the other one").

Measured reality: keyword grammars hit ~70% of real traffic in a bounded domain, and the failures are
concentrated in the long tail of phrasing — which is exactly what a tiny classifier (a distilled 100M
model, or even logistic regression on character n-grams) can cover on-chain at a fraction of a model's
cost. **Parse is the one place a small model belongs on the IC.**

### 2. Gate — the part everyone skips

Every anchor carries `confidence`, `source`, `updated_at`, `scope`. The gate answers: *do I know this
well enough to say it?* If yes, compose. If the anchors disagree or are stale, pull. If it is a personal
fact we were never told, ask — and write the answer down.

Getting this wrong is how assistants become liars: a system that always answers is worse than one that
says "you never told me that". The gate is what lets an engine with no model be trusted.

### 3. Pull — narrow, not a search engine

The engine decides *what kind of fact* it needs and calls a specific source: a weather API, a price feed,
the shop's own booking table, a documentation page through the relay. General web search is the last
resort, because a search result is the least reliable anchor there is. What it pulls becomes a
provenance-tagged anchor with a TTL, so the second question costs nothing.

### 4. Compose — the "weights" that are actually a style guide

An answer is: a **shape** chosen by intent (one line, a list of three, a refusal, a question back, a
hand-off), filled from anchors, spoken through the Gospel's voice rules, and never longer than the shape
allows. This is why the same engine can sound like Tia in chat and like a contractor's assistant in SMS:
the shapes and the voice are configuration, not training.

### 5. Model — the tail, and never the gate

The model gets called when the gate says "unknown, unpullable" or the person asks for something creative.
It answers, and its answer is *not* written into the anchors without a human-confirmed step — otherwise
the anchor store fills with guesses and the whole thing starts lying confidently.

---

## 3. What runs where (ICP is the right home, for once)

| Part | Where | Why |
|---|---|---|
| Anchors | canister, stable memory | verifiable, permanent, per-person scoped |
| Gate + compose | canister | deterministic; replicas agree; cheap |
| Tiny parser | canister (small model or classifier) | one forward pass, bounded cost |
| Pulls | off-chain (relay/worker), cached into anchors | outcall cost and consensus |
| Big model | off-chain | the tail only |

That split is the honest answer to "LLM on ICP": **the memory and the judgement belong on-chain; the
language model does not.** Ty becomes the tiny parser, not a chatbot.

---

## 4. How we find out whether it works (measure, do not argue)

Take 50 real questions from Brent's own chats — the ones Tia currently answers with "my reasoning layer
isn't wired yet". Run them through:

- the engine alone,
- the engine with a model for the tail,
- Sonnet alone.

Score each answer: **correct / acceptable / wrong / should-have-said-I-dont-know**. The engine wins if it
is correct-or-acceptable on 80% with no model, and if its "I don't know" rate is lower than the model's
wrong rate. `tools/brain_eval.py` in Rescue Desk is already the shape of this harness; extend it.

Kill criteria, agreed in advance: if the engine is under 60% on the real set, or if composing better
answers means writing a grammar per question, the model is the answer and the engine stays as the gate.

---

## 5. Build order (two weeks, each step shippable)

1. **Anchor store + gate + compose** for three intents in Rescue Desk (need, timing, price). Measure on
   the 20-reply set we already have. *(3 days)*
2. **Learning loop**: after a conversation, propose anchors; a confirmation writes them. Measure anchor
   growth per 10 conversations. *(2 days)*
3. **Pull layer** for one domain (a price or a schedule) with TTL and provenance. *(3 days)*
4. **Tiny parser** — classifier first, distilled model only if the classifier plateaus. *(3 days)*
5. **The 50-question eval**, written before step 4 finishes so the result cannot be talked around. *(1 day)*

---

## 6. The honest limits

- It will not write an essay, invent a name, or reason through a novel problem. It should say so.
- A new domain needs anchors written. That is work, and it is the point: it is knowledge you can read,
  diff and audit — which a model's weights are not.
- Real language has a long tail. The tail is what the model is for, and the discipline is not calling it
  for anything else.
- "New type of LLM" is marketing; what this actually is: **an expert system with retrieval, a confidence
  gate and a style layer** — which is unglamorous and is precisely what most personal-assistant turns
  need.
