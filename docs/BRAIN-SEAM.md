# Tia's brain seam — one switch for the model

Task #24. Tia answers almost everything from her rules: Gospel, scripture, stores,
pattern matches. That remains true — the model sits behind one seam for the turns the
rule layer cannot place (`Intent::Open`, the design's 5%).

## The seam

`backend/kip-wasm/src/modules/brain.rs`

```text
brain::answer(BrainContext) -> Answer { draft, note }
```

`modules/mod.rs` (`process`) calls it where the `MODEL_PENDING` line used to print:
after the owning module returns its draft, if the route is the model path
(`gospel:model_pending`, or a `Strategy::Model` turn that fell through to
`gospel:fallback`), the draft goes to `brain::answer`. Nothing else in the pipeline
changes: the modules keep their stores, `safety` still validates the reply, `memories`
still writes the turn, and `gospel::apply_scripture` still gets the last word, so a
matching anchor keeps its priority.

The context is `intelligence.rs`'s own bundle, under the same 12k-character budget:

- **system** (`ContextBundle::system_prompt`): identity, Gospel of Tia (frozen, from
  state), Zo's Gospel as the behavioural foundation, the matching scripture anchors,
  knowledge-graph facts, recent turns, skills and the open surface. The raw `task`
  section is left out because it is sent as the user turn.
- **user**: the live message, clipped to 10,000 characters. The browser tab appends
  the page text to the question, so "what does this Wikipedia page say about …"
  arrives grounded in the page.

### Two implementations behind the seam

| | `OutcallBrain` | `TyBrain` |
|---|---|---|
| What | IC HTTPS outcall to an OpenAI-compatible `chat/completions` endpoint | inter-canister call to Ty's `complete` (`docs/TY-SPEC.md` §3) |
| Configured by | `provider` = `openrouter`, `ty_relay` or `custom` + base URL, model, key | `provider = "ty"` + `ty_canister` principal |
| Path | `https://openrouter.ai/api/v1/chat/completions` (default), `…/v1/chat` for `ty_relay`, or any OpenAI-compatible URL | Ty's `complete` canister method |
| Auth | `Authorization: Bearer <key>` (openrouter/custom) or `x-ty-key: <key>` (ty_relay) | caller principal |

`ty_relay` is our own relay (`https://ty-relay.tia-relay.workers.dev`, repo
`brentzotiak/ty`): the same OpenAI-compatible request shape, with a Durable Object that
memoises one response per request hash so every replica receives identical bytes.
That is what makes a real model answer reach consensus today; a direct provider can
still sample differently across replicas, in which case the outcall fails consensus and
Tia falls back to her honest line.

When the Ty canister exists, setting `provider = "ty"` and the `ty_canister` principal
switches the seam to it without touching Tia's pipeline.

### Replica agreement (the `SysTransient` lesson)

- Request body is a fixed shape: `model`, two messages (`system`, `user`),
  `max_tokens`, `temperature: 0`, `stream: false`.
- `transform_brain` (a query method, the transform passed to `http_request`) canonicalises
  the provider response before replicas are compared: `ok`, the message `content`, the
  `finish` reason and `usage.{prompt_tokens,completion_tokens,total_tokens}` only.
  Headers, ids, timestamps, provider names and cost details are dropped.

## Provider configuration (admin, in canister state)

State keys live in `STATE` (MemoryId 2): `brain:provider`, `brain:base_url`,
`brain:model`, `brain:api_key`, `brain:max_tokens`, `brain:daily_tokens_per_user`,
`brain:timeout_ms`, `brain:ty_canister`. None of them is in the repo; the key is never
returned by any method (status reports `key_set` only).

Candid (also in `kip-wasm.did`):

```candid
brain_status : () -> (BrainStatus) query;
set_brain_config : (text, text, text, opt text, opt nat32, opt nat64, opt nat32, opt text)
    -> (variant { Ok : BrainStatus; Err : text });
```

`set_brain_config` is admin-only:

| arg | meaning |
|---|---|
| `provider` | `openrouter`, `ty_relay`, `custom`, or `ty` |
| `base_url` | https URL of the OpenAI-compatible API (default per provider) |
| `model` | model id; default `anthropic/claude-sonnet-4.5` (Sonnet-class, as Brent set) |
| `api_key` | `Some(key)` stores, `Some("")` clears, `None` keeps the current key |
| `max_tokens` | per-reply cap, 32–4096 (default 800) |
| `daily_tokens_per_user` | per-caller ceiling per UTC day (default 15,000) |
| `timeout_ms` | 1000–30000; the subnet's outcall deadline is ~30 s, so values above it are refused |
| `ty_canister` | optional canister principal for the TyBrain |

The Settings app has a **10. Brain** section (`frontend/src/components/Settings.jsx`):
anyone signed in sees the model path and the spend cap (tokens today / ceiling, calls
today, all-time, fallbacks, last error); an admin can set provider, base URL, model,
key, caps and timeout there. The key field is a password input and is blank after save.

## Budget guard and fallback

Checked before every model call, in `brain::answer`:

- **Per-user tokens per UTC day**: the estimated prompt (4 chars ≈ 1 token) is counted
  before the call; the reply is counted from the provider's usage. If the caller's used
  tokens today are at the ceiling, or the prompt alone would leave less than 32 tokens
  for a reply, the call is refused (`trace: brain:cap(...)`). Reply `max_tokens` is
  clamped to what is left.
- **Input and reply caps**: user turn ≤ 10,000 characters, reply ≤ `max_tokens`
  (≤ 4096), response body ≤ 64 KB.
- **Cycles**: 30 billion cycles attached per outcall (`BRAIN_CALL_CYCLES`), covering a
  64 KB response.
- **Timeout**: `timeout_ms` is clamped to the IC's ~30 s outcall ceiling and surfaced
  in Settings; a provider slower than that fails the call.
- **Failure fallback**: no key, cap reached, outcall failure, no consensus, provider
  error or an empty reply all return the rule layer's own draft unchanged
  (`gospel::model_pending_draft` — the honest "my reasoning layer isn't wired yet"
  line). Never a silent empty answer. The failure is counted (`brain:failures`,
  `brain:last_error`) and the trace says why (`brain:off`, `brain:cap`, `brain:fallback`).

With **no key set**, `brain_status.configured` is false, `seam` is `none`, and every
reply is exactly what it was before this change — Tia still answers "add reverb 40%"
instantly from the rules, and open turns still get the honest line.

## Verification on staging (2026-12-20)

- KIP upgraded in place (`khojj-syaaa-aaaao-a4uja-cai`) with the brain module; staging
  front end (`yhx6a-qiaaa-aaaao-bbxwq-cai`) redeployed with the Settings → Brain panel.
- Provider set to `ty_relay` (our memoising relay) for the staging proof; OpenRouter
  direct remains the default preset for when Brent's key is entered in Settings.
- `brain_status` shows configured, key set, model, and the spend cap.
- "what does this Wikipedia page say about the history of the internet?" gets a real
  model answer grounded in the page text; "add reverb 40%" still answers from rules
  with `strategy = rule_layer` and no model call.
- Clearing the key returns the app to its previous replies.

## What is still Brent's

A provider key, entered in **Settings → 10. Brain** (or given to Spark through the
secure card so it can be set as an admin, never in the repo or a message). OpenRouter
is the recommended first key — one key reaches every model, and a direct provider or
Ty canister later is a Settings change, not code.
