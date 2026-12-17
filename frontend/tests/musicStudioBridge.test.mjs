/**
 * Chat → Music Studio bridge: vst: and beat:reload both open the studio and
 * name the reload event the tab must fire (not only beat:reload).
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  BEAT_RELOAD_EVENT,
  MUSIC_STUDIO_SURFACE,
  VST_RELOAD_EVENT,
  musicStudioBridge,
} from '../src/lib/musicStudioBridge.js';

test('beat:reload opens the studio and asks for a parked-kit re-read', () => {
  const bridge = musicStudioBridge('beat:reload');
  assert.deepEqual(bridge, {
    open: MUSIC_STUDIO_SURFACE,
    events: [BEAT_RELOAD_EVENT],
    command: 'beat:reload',
  });
});

test('vst:set from chat opens the studio and asks for a rack re-read', () => {
  const bridge = musicStudioBridge('vst:set:eq:high:6');
  assert.equal(bridge.open, MUSIC_STUDIO_SURFACE);
  assert.deepEqual(bridge.events, [VST_RELOAD_EVENT]);
  assert.equal(bridge.command, 'vst:set:eq:high:6');
});

test('vst:add from chat is a rack reload, not only a navigate', () => {
  const bridge = musicStudioBridge('vst:add:reverb:40');
  assert.deepEqual(bridge.events, [VST_RELOAD_EVENT]);
});

test('open:music_studio refreshes both kit and rack', () => {
  const bridge = musicStudioBridge('open:music_studio:make me a trap kit');
  assert.equal(bridge.open, MUSIC_STUDIO_SURFACE);
  assert.deepEqual(bridge.events, [BEAT_RELOAD_EVENT, VST_RELOAD_EVENT]);
});

test('unrelated UI commands leave the studio alone', () => {
  assert.equal(musicStudioBridge('game:chess'), null);
  assert.equal(musicStudioBridge('open:browser:look this up'), null);
  assert.equal(musicStudioBridge(null), null);
  assert.equal(musicStudioBridge(''), null);
});
