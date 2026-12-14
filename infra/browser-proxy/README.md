# Tia's page relay (Cloudflare Worker)

Fetches one page and returns it so the Browser tab can show it in a frame, with the
person's own browser running the JavaScript. Replaces the canister HTTPS outcall for
*reading* a page — the outcall keeps failing when replicas disagree on the bytes.

- `GET /?url=https://example.com/page` with header `x-tia-key: <RELAY_KEY>`
- Strips `x-frame-options` and `content-security-policy`, adds `<base>`, rewrites links
  back through the relay, follows up to 4 redirects, each checked for private addresses.
- `GET /health` → `ok` (no key needed).
- Refuses anything that is not public http(s): localhost, 10/8, 172.16/12, 192.168/16,
  link-local and cloud-metadata addresses, IPv6 loopback/unique-local/link-local.

Deploy (needs a Cloudflare login — Brent's step, one time):

```bash
cd infra/browser-proxy
npx wrangler deploy
npx wrangler secret put RELAY_KEY     # paste a long random string
```

Then point `view.zotiak.ai` at it (uncomment `routes` in `wrangler.toml`) and give the
same value to the app as `VITE_RELAY_KEY` at build time.

Tests: `npm test` (13 cases, no network).
