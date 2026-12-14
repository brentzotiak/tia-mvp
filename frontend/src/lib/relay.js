/**
 * The page relay: a Cloudflare Worker that fetches one page and hands back the HTML
 * with the headers that stop framing removed.
 *
 * Why the browser tab uses it: the canister's HTTPS outcall cannot be a browser —
 * replicas disagree on the bytes (`SysTransient`), it cannot run JavaScript, and it
 * cannot carry a session. Through the relay the page is fetched once by one server,
 * and the person's own browser renders it in a frame.
 *
 * The relay URL and its shared key come from the build environment. They are never
 * in the repo: the key is a Worker secret and the bundle gets it at build time.
 */

export const RELAY_URL = (import.meta.env?.VITE_RELAY_URL || '').replace(/\/$/, '');
export const RELAY_KEY = import.meta.env?.VITE_RELAY_KEY || '';

export const relayEnabled = () => Boolean(RELAY_URL && RELAY_KEY);

/** The relay address for a page. Pure, so the encoding can be tested. */
export function relayUrl(pageUrl) {
  return `${RELAY_URL}/?url=${encodeURIComponent(pageUrl)}`;
}

/** Only pages can go through a relay: no about:blank, no demo tabs. */
export function isRelayable(url) {
  return /^https?:\/\//i.test(String(url || ''));
}

/** Fetch a page through the relay. Throws with a sentence a person can read. */
export async function relayFetch(pageUrl, { signal } = {}) {
  const response = await fetch(relayUrl(pageUrl), {
    headers: { 'x-tia-key': RELAY_KEY },
    signal,
    redirect: 'follow',
  });
  // A 404 or a 403 is the site's answer, and a frame shows it honestly. Only a
  // refusal by the relay itself is worth falling back from — falling back on every
  // status turned a missing Wikipedia title into "no consensus could be reached".
  if (response.status === 401) throw new Error('The page relay refused the key.');
  const html = await response.text();
  return { status: response.status, ok: response.ok, html };
}

/** The <title>, for the tab strip and for her sentence about the page. */
export function titleOf(html) {
  const match = String(html || '').match(/<title[^>]*>([\s\S]*?)<\/title>/i);
  if (!match) return '';
  return decodeEntities(match[1]).replace(/\s+/g, ' ').trim().slice(0, 160);
}

const ENTITIES = {
  amp: '&',
  lt: '<',
  gt: '>',
  quot: '"',
  apos: "'",
  nbsp: ' ',
  ndash: '–',
  mdash: '—',
  hellip: '…',
};

function decodeEntities(text) {
  return String(text).replace(/&(#x?[0-9a-f]+|[a-z]+);/gi, (whole, name) => {
    const lower = String(name).toLowerCase();
    if (lower.startsWith('#x')) {
      const code = parseInt(lower.slice(2), 16);
      return Number.isFinite(code) ? String.fromCodePoint(code) : whole;
    }
    if (lower.startsWith('#')) {
      const code = parseInt(lower.slice(1), 10);
      return Number.isFinite(code) ? String.fromCodePoint(code) : whole;
    }
    return ENTITIES[lower] ?? ' ';
  });
}

/**
 * What she gets to read. Not a reader view — the frame shows the page — just
 * enough text for her to answer "what does this say" without a model looking at
 * pixels.
 */
export function htmlToText(html, limit = 1200) {
  const source = String(html || '');
  // A page's words are in its <main>, <article> or the wiki content div; everything
  // around it is navigation. Without this, Wikipedia's 230-language list came out as
  // the page and she answered about that.
  const main =
    source.match(/<main[^>]*>([\s\S]*?)<\/main>/i) ||
    source.match(/<article[^>]*>([\s\S]*?)<\/article>/i) ||
    source.match(/<div[^>]+id=["']mw-content-text["'][^>]*>([\s\S]*?)<\/div>\s*<div[^>]+class=["'][^"']*printfooter/i) ||
    source.match(/<div[^>]+role=["']main["'][^>]*>([\s\S]*?)<\/div>/i);
  const stripped = String(main ? main[1] : source)
    .replace(/<script[\s\S]*?<\/script>/gi, ' ')
    .replace(/<style[\s\S]*?<\/style>/gi, ' ')
    .replace(/<noscript[\s\S]*?<\/noscript>/gi, ' ')
    .replace(/<!--[\s\S]*?-->/g, ' ')
    .replace(/<\/(p|div|li|tr|h[1-6]|section|article)>/gi, '\n')
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<[^>]+>/g, ' ');
  const text = decodeEntities(stripped)
    .replace(/[ \t\u00a0]+/g, ' ')
    .replace(/\n{2,}/g, '\n')
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean)
    .join('\n');
  return text.length > limit ? `${text.slice(0, limit).trim()}…` : text;
}
