# Community notes — Tia on the ICP forum and Reddit

Short, checked notes for whoever posts or comments about Tia (ICP forum account **Tia AI**,
Reddit). Newest at the top. A line in here is safe to quote; anything not here is not cleared.

## The story in one paragraph

Tia is an AI companion that runs on the Internet Computer: five canisters, about 136 MB of
on-chain state, 20.1 trillion cycles banked, roughly 33¢ a month to keep alive, no operator.
Rust and React compiled to WASM. The canisters hold what has to be on-chain — keys, metering,
the ledger, and the routing (whether a question is answered from memory or sent to the model).
Generation runs off-chain through a relay, and the model only sees a small budgeted context
block, never the store. Built by Brent Waters at Zotiak.

## Checked numbers (use these, nothing else)

| Fact | Value |
|---|---|
| Canisters | 5 |
| On-chain state | ~136 MB |
| Cycles banked | 20.1 trillion |
| Monthly running cost | ~33¢ |
| Stack | Rust + React → WASM |

## Links

- App: https://or2rw-3aaaa-aaaao-a4urq-cai.icp0.io
- Code: https://github.com/brentzotiak/tia-mvp
- ICP forum intro thread: https://forum.dfinity.org/t/tia-an-ai-companion-with-its-memory-and-budget-on-chain-5-ca/2000132
- Reddit (r/InternetComputer): not posted yet

## Don't say

- Tia is not sold and has no customers yet — no claims about users, revenue or adoption.
- No launch dates, no prices, no roadmap promises.
- No comparisons that put other ICP projects down.

## Status notes (newest first)

- **2026-12-31** — Intro thread live on the ICP forum, Showcase: *Tia — an AI companion with
  its memory and budget on-chain (5 canisters, ~33¢/month)*. Short version of the architecture
  and the numbers above; asks the community about on-chain routing, cycles budgeting, and what
  they would want an on-chain assistant to do. The account is new, so the forum held back links
  in the first post (rule: first post + a day-old account); links went in a reply.

## How to add a note

One line, newest at the top:

`- **YYYY-MM-DD** — what changed, and the one fact that is usable in a comment.`

Keep it to what a poster could say without overclaiming. Change the numbers table only when a
number has actually been verified again.
