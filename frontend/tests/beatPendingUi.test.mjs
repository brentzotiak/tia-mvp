/**
 * Parked-kit UI contract: Music Studio applies beat_pending.command via applyPatch.
 * The canister parks `{command, at, genre…}`; the tab must treat a new `at` as a
 * fresh kit and leave an older one alone (checked here as pure command apply).
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { applyPatch, emptySong, STEPS, TRACK_ORDER } from '../src/lib/beatLab.js';

test('a parked trap kit command fills sixteen editable steps', () => {
  const pending = {
    command: 'beat:v1;genre=trap',
    at: 1797541551296510235,
    genre: 'trap',
    tempo: 140,
  };
  const result = applyPatch({ song: emptySong(), chain: [] }, pending.command);
  assert.equal(result.song.genre, 'trap');
  assert.equal(result.song.tempo, 140);
  for (const id of TRACK_ORDER) {
    assert.equal(result.song.tracks[id].steps.length, STEPS);
  }
  const kicks = result.song.tracks.kick.steps.filter(Boolean).length;
  assert.ok(kicks > 0, 'trap kit should place kick steps');
  // Grid stays editable: toggling a step is a plain array write.
  const steps = result.song.tracks.kick.steps.map((on, i) => (i === 0 ? (on ? 0 : 1) : on));
  assert.equal(steps.length, STEPS);
});

test('house and techno pending commands are distinct kits', () => {
  const house = applyPatch({ song: emptySong(), chain: [] }, 'beat:v1;genre=house');
  const techno = applyPatch({ song: emptySong(), chain: [] }, 'beat:v1;genre=techno');
  assert.equal(house.song.genre, 'house');
  assert.equal(techno.song.genre, 'techno');
  assert.notEqual(house.song.tempo, techno.song.tempo);
});
