/**
 * What a sentence in the browser chat asks the page to do, read without a model.
 *
 * Brent wrote "I switch control to you.. Can you go to wikipedia.org" and got a
 * comment instead of Wikipedia: the old parser only understood a bare imperative
 * at the very start of the message ("go to X"), and handing her the controls did
 * nothing at all. These functions are the whole decision — the component only
 * carries it out — so it can be tested without a browser.
 */

/** Surfaces are opened by the Software Center, never by the browser. */
const SURFACE_WORDS =
  /\b(?:software center|game station|music studio|task manager|vector generator|image editor|pdf tools|workstation|excel|notes|drawing|calendar|chat|files|settings)\b/i;

/** The page cue, found anywhere in the sentence, not only at its start. */
const PAGE_CUE =
  /\b(?:go to|navigate to|navigate|pull up|take me to|head to|visit|show me|open)\s+(.+)$/i;

const CONTROLS_OFFERED = [
  /\b(?:switch|switching|hand|handing|give|giving)\b[^.]{0,24}\bcontrol\b[^.]{0,16}\bto you\b/i,
  /\byou(?:'ve| have)? (?:got |get )?(?:the )?control\b/i,
  /\byou (?:can )?drive\b/i,
];

/** Same server-rendered search the address bar uses. A name is not a domain. */
const searchUrl = (query) =>
  `https://html.duckduckgo.com/html/?q=${encodeURIComponent(query)}`;

/** A domain or a URL, cleaned of the politeness around it. A name such as
 *  "the New York Times" is that search. A Software Center surface stays null
 *  so "open the game station" is not hijacked into a search. */
export function toPageTarget(raw) {
  const cleaned = String(raw || '')
    .replace(/[.?!]+\s*$/, '')
    .replace(/\s+(?:please|for me|right now|now|thanks|tia)$/i, '')
    .trim();
  if (!cleaned) return null;
  if (SURFACE_WORDS.test(cleaned)) return null;
  if (/^https?:\/\//i.test(cleaned)) return cleaned;
  // A bare domain: wikipedia.org, news.ycombinator.com, example.com/a?b=1
  if (/^(?:[\w-]+\.)+[a-z]{2,}(?::\d+)?(?:[/?#]\S*)?$/i.test(cleaned)) {
    return `https://${cleaned}`;
  }
  return searchUrl(cleaned);
}

/**
 * Everything the sentence asks for, in order. One message can do both — Brent's
 * "I switch control to you.. Can you go to wikipedia.org" hands the tab over AND
 * names the page, and answering only the first half left him on Example Domain.
 *
 * @returns {Array<{kind: 'control'|'open'|'nextTab'|'closeTab'|'newTab', target?: string}>}
 */
export function parsePageCommands(text) {
  const t = String(text || '').trim();
  if (!t) return [];
  const cmds = [];
  if (CONTROLS_OFFERED.some((re) => re.test(t))) cmds.push({ kind: 'control' });
  const nav = t.match(PAGE_CUE);
  const target = nav && toPageTarget(nav[1]);
  if (target) {
    cmds.push({ kind: 'open', target });
    return cmds;
  }
  if (/^(next tab|next)$/i.test(t)) cmds.push({ kind: 'nextTab' });
  else if (/^close (this )?tab$/i.test(t)) cmds.push({ kind: 'closeTab' });
  else if (/^new tab$/i.test(t)) cmds.push({ kind: 'newTab' });
  return cmds;
}

/** The first command only, for a caller that handles one at a time. */
export function parsePageCommand(text) {
  return parsePageCommands(text)[0] || null;
}
