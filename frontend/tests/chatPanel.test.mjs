/**
 * The resizable chat column, held to its limits.
 *
 * Run with `npm test` (node --test). The point of these: a drag can never make the
 * page unusable, and a stored width from a wider window cannot hide the page on a
 * narrow one.
 */

import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  DEFAULT_CHAT_WIDTH,
  MAX_CHAT_WIDTH,
  MIN_CHAT_WIDTH,
  clampChatWidth,
  widthFromPointer,
} from '../src/lib/chatPanel.js';

test('a sensible width stays where it is', () => {
  assert.equal(clampChatWidth(400, 1400), 400);
  assert.equal(clampChatWidth(DEFAULT_CHAT_WIDTH, 1400), DEFAULT_CHAT_WIDTH);
});

test('neither side can be dragged out of existence', () => {
  assert.equal(clampChatWidth(10, 1400), MIN_CHAT_WIDTH);
  assert.equal(clampChatWidth(5000, 1400), MAX_CHAT_WIDTH);
  // The page keeps at least 320px: on a 700px window she gets 380 at most.
  assert.equal(clampChatWidth(600, 700), 380);
  assert.equal(clampChatWidth(600, 500), MIN_CHAT_WIDTH);
});

test('a stored width from a big screen does not break a small one', () => {
  // 640 was fine at 1600px; at 900 the page would have been squeezed.
  assert.equal(clampChatWidth(640, 900), 580);
});

test('a drag reads as the distance from the right edge', () => {
  assert.equal(widthFromPointer(1000, 1400), 400);
  assert.equal(widthFromPointer(1395, 1400), MIN_CHAT_WIDTH);
  assert.equal(widthFromPointer(0, 1400), MAX_CHAT_WIDTH);
});

test('nonsense in, default out', () => {
  assert.equal(clampChatWidth(undefined, 1400), DEFAULT_CHAT_WIDTH);
  assert.equal(clampChatWidth('wide', 1400), DEFAULT_CHAT_WIDTH);
  assert.equal(clampChatWidth(NaN, Infinity), DEFAULT_CHAT_WIDTH);
});
