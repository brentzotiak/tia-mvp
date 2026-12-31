/**
 * Task Manager add (matrix S-05 / issue #50).
 *
 * The surface used to send recurrence "none"; the canister stores a one-shot as
 * "once" and refused "none". These checks hold the UI call and the wrapper
 * default to a value create_reminder accepts, so the two cannot drift again.
 */

import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import assert from 'node:assert/strict';

const frontendRoot = join(dirname(fileURLToPath(import.meta.url)), '..');
const surface = readFileSync(
  join(frontendRoot, 'src/components/software/TasksSurface.jsx'),
  'utf8',
);
const tia = readFileSync(join(frontendRoot, 'src/services/tia.js'), 'utf8');

test('Task Manager add sends recurrence once', () => {
  assert.match(surface, /createReminder\(identity, text, at, 'once'\)/);
  assert.doesNotMatch(surface, /createReminder\([^)]*'none'/);
});

test('createReminder defaults to once, not none', () => {
  assert.match(tia, /export async function createReminder\(identity, title, at, recurrence = 'once'\)/);
  assert.doesNotMatch(tia, /recurrence = 'none'/);
});
