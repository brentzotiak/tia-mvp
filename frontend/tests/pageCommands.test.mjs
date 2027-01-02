/**
 * The browser chat's page commands, held to Brent's own sentences.
 *
 * Run with `npm test` (node --test). Every case below is either something he typed
 * at the Browser tab or something that must NOT hijack it: "I switch control to
 * you.. Can you go to wikipedia.org" left him on Example Domain while she said she
 * had the controls.
 */

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { parsePageCommand, parsePageCommands, toPageTarget } from '../src/lib/pageCommands.js';

const kinds = (text) => parsePageCommands(text).map((c) => c.kind);

test('his sentence does both halves: the tab and the page', () => {
  const cmds = parsePageCommands('I switch control to you.. Can you go to wikipedia.org');
  assert.deepEqual(cmds.map((c) => c.kind), ['control', 'open']);
  assert.equal(cmds[1].target, 'https://wikipedia.org');
});

test('his phrasing navigates, not only a bare imperative', () => {
  const open = (text) => parsePageCommands(text).find((c) => c.kind === 'open');
  assert.equal(open('Can you go to wikipedia.org')?.target, 'https://wikipedia.org');
  assert.equal(open('could you pull up news.ycombinator.com please')?.target, 'https://news.ycombinator.com');
  assert.equal(open('go to wikipedia.org')?.target, 'https://wikipedia.org');
  assert.equal(open('take me to example.com/a?b=1')?.target, 'https://example.com/a?b=1');
  assert.equal(open('TIA, visit icanhazdadjoke.com')?.target, 'https://icanhazdadjoke.com');
  assert.equal(open('show me https://wikipedia.org')?.target, 'https://wikipedia.org');
});

test('handing her the controls is a command, not small talk', () => {
  assert.deepEqual(kinds('I switch control to you'), ['control']);
  assert.deepEqual(kinds('you have control now'), ['control']);
  assert.deepEqual(kinds('you can drive this tab'), ['control']);
});

test('surfaces and ordinary questions are left to the rest of the app', () => {
  for (const text of [
    'open the game station',
    'take me to the music studio',
    'open the software center',
    'can you read gospel of Zo as well?',
    'hi tia I am in browser now',
    'what is on this page',
    'add reverb',
  ]) {
    assert.deepEqual(parsePageCommands(text), [], text);
  }
});

test('a named place is a search, not a domain', () => {
  const open = (text) => parsePageCommands(text).find((c) => c.kind === 'open');
  assert.equal(
    open('go to the new york times')?.target,
    'https://html.duckduckgo.com/html/?q=the%20new%20york%20times',
  );
  assert.equal(
    open('can you pull up the New York Times please')?.target,
    'https://html.duckduckgo.com/html/?q=the%20New%20York%20Times',
  );
  assert.equal(
    open('go to the New York Times')?.target,
    'https://html.duckduckgo.com/html/?q=the%20New%20York%20Times',
  );
});

test('toPageTarget maps a worded name, a domain, and a URL', () => {
  assert.equal(
    toPageTarget('the New York Times'),
    'https://html.duckduckgo.com/html/?q=the%20New%20York%20Times',
  );
  assert.equal(toPageTarget('nytimes.com'), 'https://nytimes.com');
  assert.equal(toPageTarget('wikipedia.org'), 'https://wikipedia.org');
  assert.equal(toPageTarget('https://www.nytimes.com'), 'https://www.nytimes.com');
  assert.equal(toPageTarget('https://wikipedia.org'), 'https://wikipedia.org');
});

test('workstation surfaces are not treated as pages', () => {
  for (const surface of [
    'the game station',
    'Music Studio',
    'the software center',
    'Task Manager',
    'the workstation',
    'Excel',
    'Settings',
  ]) {
    assert.equal(toPageTarget(surface), null, surface);
  }
  assert.deepEqual(parsePageCommands('go to the game station'), []);
  assert.deepEqual(parsePageCommands('open Music Studio'), []);
  assert.deepEqual(parsePageCommands('take me to the software center'), []);
});

test('tabs still work, and a missing target is not a crash', () => {
  assert.deepEqual(kinds('next tab'), ['nextTab']);
  assert.deepEqual(kinds('close this tab'), ['closeTab']);
  assert.deepEqual(kinds('new tab'), ['newTab']);
  assert.equal(toPageTarget(''), null);
  assert.equal(toPageTarget('the game station'), null);
  assert.equal(parsePageCommand(''), null);
});
