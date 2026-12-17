/**
 * Software Center open / clear-replace for gated tiles.
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  honourSoftwareOpen,
  surfaceFromOpenCommand,
} from '../src/lib/softwareOpen.js';

const SURFACES = {
  music_studio: {},
  games: {},
  notes: {},
};

test('surfaceFromOpenCommand reads open:<id>', () => {
  assert.equal(surfaceFromOpenCommand('open:excel:spreadsheet'), 'excel');
  assert.equal(surfaceFromOpenCommand('open:software:'), 'software');
  assert.equal(surfaceFromOpenCommand('open:music_studio:x'), 'music_studio');
  assert.equal(surfaceFromOpenCommand('vst:add:reverb'), null);
  assert.equal(surfaceFromOpenCommand(null), null);
});

test('honourSoftwareOpen opens ready tiles and clears the rest', () => {
  assert.equal(honourSoftwareOpen('music_studio', SURFACES), 'music_studio');
  assert.equal(honourSoftwareOpen('games', SURFACES), 'games');
  // Gated / not built: must not leave the previous studio open.
  assert.equal(honourSoftwareOpen('excel', SURFACES), null);
  assert.equal(honourSoftwareOpen('image', SURFACES), null);
  assert.equal(honourSoftwareOpen('pdf', SURFACES), null);
  assert.equal(honourSoftwareOpen('software', SURFACES), null);
  assert.equal(honourSoftwareOpen('software_center', SURFACES), null);
  assert.equal(honourSoftwareOpen('', SURFACES), null);
});
