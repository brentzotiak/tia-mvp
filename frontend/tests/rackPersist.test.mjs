/**
 * Song/grid rides with the rack on every save.
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { emptySong, generateSong } from '../src/lib/beatLab.js';
import { rackSavePayload } from '../src/lib/rackPersist.js';

test('rackSavePayload always carries the song with the chain', () => {
  const song = generateSong('trap', 7);
  const payload = rackSavePayload([{ effect: 'eq', enabled: true, params: {} }], [], song);
  assert.equal(payload.song.genre, 'trap');
  assert.equal(payload.song.tracks.kick.steps.length, 16);
  assert.equal(payload.chain[0].effect, 'eq');
});

test('rackSavePayload keeps an empty grid song rather than dropping it', () => {
  const payload = rackSavePayload([], [], emptySong());
  assert.ok(payload.song);
  assert.equal(payload.song.genre, 'empty');
  assert.equal(payload.song.tracks.kick.steps.length, 16);
});
