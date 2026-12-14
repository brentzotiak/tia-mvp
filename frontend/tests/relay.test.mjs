/**
 * The relay's client half: building the address, and turning a page into text.
 *
 * Run with `npm test`. No network here — `relayFetch` is exercised by the browser
 * check and by the worker's own tests.
 */

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { htmlToText, isRelayable, relayUrl, titleOf } from '../src/lib/relay.js';

test('a page is encoded into one relay URL', () => {
  // RELAY_URL is empty in a test build; the shape is what matters.
  assert.equal(
    relayUrl('https://en.wikipedia.org/wiki/Internet Computer'),
    '/?url=https%3A%2F%2Fen.wikipedia.org%2Fwiki%2FInternet%20Computer',
  );
});

test('only real pages are relayable', () => {
  assert.equal(isRelayable('https://example.com'), true);
  assert.equal(isRelayable('http://example.com'), true);
  assert.equal(isRelayable('about:blank'), false);
  assert.equal(isRelayable(''), false);
  assert.equal(isRelayable(undefined), false);
});

test('the title comes out clean', () => {
  assert.equal(titleOf('<html><head><title>  Example\n  Domain </title></head></html>'), 'Example Domain');
  assert.equal(titleOf('<html><head><title>A &amp; B</title></head></html>'), 'A & B');
  assert.equal(titleOf('<html></html>'), '');
});

test('she reads words, not markup', () => {
  const html = `<html><head><title>t</title><style>p{color:red}</style></head>
    <body><script>alert('x')</script><h1>Internet Computer</h1>
    <p>The Internet Computer is a &quot;blockchain computer&quot;.</p>
    <!-- a comment --><ul><li>One</li><li>Two</li></ul></body></html>`;
  const text = htmlToText(html);
  assert.match(text, /Internet Computer/);
  assert.match(text, /a "blockchain computer"/);
  assert.match(text, /One/);
  assert.doesNotMatch(text, /alert|<p>|color:red/);
});

test('long pages are cut, with a mark that they were', () => {
  const text = htmlToText(`<p>${'word '.repeat(2000)}</p>`, 100);
  assert.ok(text.length <= 101, String(text.length));
  assert.ok(text.endsWith('…'));
});
