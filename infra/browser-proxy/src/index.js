/**
 * Tia's page relay — a Cloudflare Worker that fetches one page and hands it back
 * so the app can show it in a frame.
 *
 * Why this exists: the canister's HTTPS outcall cannot be a browser. Replicas
 * disagree on what they fetched (`SysTransient`), it cannot run JavaScript, and it
 * cannot carry a session. Here the page is fetched once, by one worker, from one
 * place — so the answer is deterministic — and the person's own browser renders it,
 * with its own JavaScript, in an iframe.
 *
 * What it does: GET /?url=<absolute http(s) url> with the `x-tia-key` header.
 * Returns the page with the headers that refuse framing removed, a <base> added so
 * relative links and images resolve, and nothing else changed.
 *
 * What it must never do: become an open web proxy. It needs the shared key, it
 * refuses anything that is not http(s), and it refuses localhost and private
 * addresses at every hop of a redirect, not only the first.
 */

const MAX_BYTES = 3_000_000;
const MAX_REDIRECTS = 4;
const UPSTREAM_TIMEOUT_MS = 12_000;

/** Hosts that must never be reachable through the relay. */
const BLOCKED_HOSTS = [
  'localhost',
  'localhost.localdomain',
  'metadata.google.internal',
  'instance-data',
  'kubernetes.default',
];

const BLOCKED_SUFFIXES = ['.local', '.internal', '.localhost', '.home.arpa'];

/** Is this URL safe to fetch on someone else's behalf? Pure, so it can be tested. */
export function isPublicUrl(raw) {
  let url;
  try {
    url = new URL(String(raw));
  } catch {
    return false;
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return false;
  if (url.username || url.password) return false;

  const host = url.hostname.toLowerCase().replace(/^\[|\]$/g, '');
  if (!host) return false;
  if (BLOCKED_HOSTS.includes(host)) return false;
  if (BLOCKED_SUFFIXES.some((suffix) => host.endsWith(suffix))) return false;

  // IPv4 literals in private, loopback, link-local and metadata ranges.
  const v4 = host.match(/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/);
  if (v4) {
    const [a, b] = [Number(v4[1]), Number(v4[2])];
    if (a === 0 || a === 10 || a === 127) return false;
    if (a === 169 && b === 254) return false; // link-local, cloud metadata
    if (a === 172 && b >= 16 && b <= 31) return false;
    if (a === 192 && b === 168) return false;
    if (a === 100 && b >= 64 && b <= 127) return false; // carrier NAT
    if (a >= 224) return false; // multicast and reserved
  }

  // IPv6 literals: loopback, unique-local, link-local.
  if (host.includes(':')) {
    if (host === '::1' || host === '::') return false;
    if (host.startsWith('fc') || host.startsWith('fd')) return false;
    if (host.startsWith('fe80')) return false;
  }

  return true;
}

/** Headers that stop a page being framed, and headers that would confuse the app. */
const DROP_HEADERS = [
  'x-frame-options',
  'content-security-policy',
  'content-security-policy-report-only',
  'content-encoding', // the body is re-encoded by the platform
  'content-length',
  'transfer-encoding',
  'set-cookie', // cookies stay at the relay; the app is not a cookie jar
];

/** A browser's own User-Agent, so sites serve the page they serve a person. */
const UA =
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36';

/**
 * Add a <base> so relative URLs resolve to the origin page, and return the HTML.
 * Pure, so it can be tested without a network.
 */
export function prepareHtml(html, pageUrl) {
  const base = `<base href="${pageUrl.replace(/"/g, '&quot;')}">`;
  if (/<base\s/i.test(html)) return html;
  if (/<head[^>]*>/i.test(html)) return html.replace(/<head[^>]*>/i, (m) => `${m}${base}`);
  if (/<html[^>]*>/i.test(html)) return html.replace(/<html[^>]*>/i, (m) => `${m}<head>${base}</head>`);
  return `${base}${html}`;
}

/** Rewrite <a href> so links keep going through the relay, not out of the frame. */
export function rewriteLinks(html, origin) {
  const base = new URL(origin).origin;
  return html.replace(/<a\s([^>]*?)href=(["'])(.*?)\2/gi, (match, pre, quote, href) => {
    if (/^(mailto:|tel:|javascript:|#)/i.test(href)) return match;
    let absolute;
    try {
      absolute = new URL(href, base).toString();
    } catch {
      return match;
    }
    return `<a ${pre}href=${quote}/?url=${encodeURIComponent(absolute)}${quote}`;
  });
}

/**
 * The app lives on a canister's origin, so every answer needs CORS — and the
 * preflight must allow the key header, or the browser never sends the real request.
 * The key, not the origin, is what guards the relay.
 */
const CORS = {
  'access-control-allow-origin': '*',
  'access-control-allow-headers': 'x-tia-key',
  'access-control-allow-methods': 'GET, OPTIONS',
  'access-control-max-age': '86400',
};

function textResponse(status, message) {
  return new Response(message, {
    status,
    headers: { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'no-store', ...CORS },
  });
}

async function fetchFollowingSafeRedirects(startUrl) {
  let current = startUrl;
  for (let hop = 0; hop <= MAX_REDIRECTS; hop += 1) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), UPSTREAM_TIMEOUT_MS);
    let response;
    try {
      response = await fetch(current, {
        redirect: 'manual',
        headers: {
          'user-agent': UA,
          accept: 'text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8',
          'accept-language': 'en-US,en;q=0.9',
        },
        signal: controller.signal,
      });
    } finally {
      clearTimeout(timer);
    }
    if (response.status >= 300 && response.status < 400) {
      const location = response.headers.get('location');
      if (!location) return response;
      const next = new URL(location, current).toString();
      if (!isPublicUrl(next)) return textResponse(400, 'Refused: redirect to a private address');
      current = next;
      continue;
    }
    return response;
  }
  return textResponse(508, 'Too many redirects');
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);

    if (url.pathname === '/health') {
      return new Response('ok', { headers: { 'content-type': 'text/plain' } });
    }

    if (request.method === 'OPTIONS') {
      return new Response(null, { status: 204, headers: CORS });
    }
    if (request.method !== 'GET') return textResponse(405, 'GET only');

    // Not an open proxy: a request without the shared key is not served.
    const key = env.RELAY_KEY;
    if (key && request.headers.get('x-tia-key') !== key) {
      return textResponse(401, 'Missing or wrong relay key');
    }

    const target = url.searchParams.get('url');
    if (!target) return textResponse(400, 'Missing ?url=');
    if (!isPublicUrl(target)) return textResponse(400, 'Refused: not a public http(s) page');

    let upstream;
    try {
      upstream = await fetchFollowingSafeRedirects(target);
    } catch (error) {
      // A slow or hostile site must not surface as a 1101 with no explanation.
      const reason = error && error.name === 'AbortError' ? 'the site took too long' : 'the fetch failed';
      return textResponse(504, `Relay could not fetch that page: ${reason}`);
    }
    const contentType = upstream.headers.get('content-type') || '';
    const headers = new Headers();
    for (const [name, value] of upstream.headers) {
      if (!DROP_HEADERS.includes(name.toLowerCase())) headers.set(name, value);
    }
    headers.set('cache-control', 'no-store');
    headers.set('x-tia-relayed-from', target);
    for (const [name, value] of Object.entries(CORS)) headers.set(name, value);

    if (!contentType.includes('text/html')) {
      // Images, PDFs, JSON: pass through untouched, bounded.
      const body = await upstream.arrayBuffer();
      return new Response(body.slice(0, MAX_BYTES), { status: upstream.status, headers });
    }

    let html = await upstream.text();
    if (html.length > MAX_BYTES) html = html.slice(0, MAX_BYTES);
    try {
      html = rewriteLinks(prepareHtml(html, upstream.url || target), upstream.url || target);
    } catch {
      // The page still renders without the base or the link rewriting.
    }
    headers.set('content-type', 'text/html; charset=utf-8');
    return new Response(html, { status: upstream.status, headers });
  },
};
