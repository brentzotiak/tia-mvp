/**
 * Open-tab / surface context for chat turns (#14).
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  chatMetaFromContext,
  currentSurfaceContext,
  tabFromPath,
} from '../src/lib/surfaceContext.js';

test('tabFromPath maps app routes', () => {
  assert.equal(tabFromPath('/app/browser'), 'browser');
  assert.equal(tabFromPath('/app/software'), 'software');
  assert.equal(tabFromPath('/app/chat'), 'chat');
  assert.equal(tabFromPath('/app/files'), 'files');
  assert.equal(tabFromPath('/app/scripture'), 'scripture');
  assert.equal(tabFromPath('/login'), 'chat');
});

test('currentSurfaceContext drops software surface when not on Software tab', () => {
  const ctx = currentSurfaceContext({
    pathname: '/app/chat',
    surface: 'music_studio',
  });
  assert.equal(ctx.tab, 'chat');
  assert.equal(ctx.surface, '');
});

test('currentSurfaceContext keeps Music Studio on the Software tab', () => {
  const ctx = currentSurfaceContext({
    pathname: '/app/software',
    surface: 'music_studio',
  });
  assert.equal(ctx.tab, 'software');
  assert.equal(ctx.surface, 'music_studio');
});

test('chatMetaFromContext builds candid key/value rows', () => {
  const meta = chatMetaFromContext({
    tab: 'browser',
    surface: '',
    page: 'https://example.com',
  });
  assert.deepEqual(meta, [
    { key: 'tab', value: 'browser' },
    { key: 'page', value: 'https://example.com' },
  ]);
  assert.deepEqual(chatMetaFromContext(null), []);
});
