# Canister upgrade: chat surface meta (PR #22)

**Status (2026-12-17):** kip upgraded + candid MetaEntry live; staging FE
deployed (`index-DereZY2Z.js`). Production FE **not** upgraded yet — only after
click-through on staging.

~~Do not run this until Brent says so.~~ Mainnet upgrade costs cycles; empty
`vec {}` still works for old callers.

## What changed

`send_message(text, modality, meta)` meta went from empty records
(`vec record {}`) to key/value rows:

```candid
vec record { key: text; value: text }
```

Typical keys from the app: `tab`, `surface`, `page`. An empty `vec {}` still
decodes. A non-empty old `vec { record {} }` does not — only the live React
client sent meta, and it always sent `[]` before this change.

Backend: `notice_from_meta` updates `active` from those keys so “where am I”
and Music Studio follow-ups match the chrome, not only the last `open_for`.

## Order (kip first or FE first?)

1. **Upgrade kip-wasm** (`khojj`) so new meta is accepted.
2. **Deploy staging front end** (`tia-staging` / yhx6a) and click-test.
3. **Deploy production front end** (`tia-frontend` / or2rw) only after staging.

Staging FE against an un-upgraded kip still works if it sends `[]`. An upgraded
kip with the old FE also works (empty meta). The broken combo is only a custom
client that sent non-empty empty-records.

## Commands (WSL + `tia-secure`)

From the repo root, after `git status` is clean on the commit you intend:

```bash
export PATH="$HOME/.local/share/dfx/bin:$HOME/.cargo/bin:$PATH"
export DFX_WARNING=-mainnet_plaintext_identity

# 1. Backend — upgrade only, keep stable memory
dfx deploy kip-wasm --network ic --identity tia-secure --mode upgrade

# 2. Smoke: empty meta (old shape) still answers
dfx canister call khojj-syaaa-aaaao-a4uja-cai send_message \
  '("where am I", variant { Text }, vec {})' --network ic

# 3. Smoke: surface meta
dfx canister call khojj-syaaa-aaaao-a4uja-cai send_message \
  '("where am I", variant { Text }, vec { record { key = "tab"; value = "software" }; record { key = "surface"; value = "music_studio" } })' \
  --network ic --identity tia-secure

# 4. Staging FE, then production FE (only after click-through)
dfx deploy tia-staging  --network ic --identity tia-secure
# dfx deploy tia-frontend --network ic --identity tia-secure
```

Interactive scripts under `scripts/deploy-mainnet.sh` and `deploy.sh` ask for
`yes` and target more than kip — prefer the single-canister commands above.

## After upgrade

- From Chat on Music Studio: “where am I” should name Music Studio.
- From Software Center grid (no tile): Software Center.
- From Browser with a page open: Browser and the URL (when `page` meta is sent).
- Confirm `take_ui_command` still returns `vst:…` / `beat:reload` after rack/kit asks
  (PRs #18–#20 behaviour).

## Out of scope here

- Promote scripture anchors.
- Upgrading ADMIN_DB / USER_DB / SKILLS_DB (unchanged by this candid edit).
