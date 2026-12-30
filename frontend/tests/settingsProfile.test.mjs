/**
 * Settings → 1 Profile Save (matrix T-02).
 *
 * Save Changes had no handler, and Settings never asked useUser() for
 * updateProfile. These checks hold the form payload and the wiring so the
 * button cannot go dead again.
 */

import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  emailOpt,
  profileFromFields,
  timezoneChoices,
} from '../src/lib/profileForm.js';

const frontendRoot = join(dirname(fileURLToPath(import.meta.url)), '..');
const settings = readFileSync(
  join(frontendRoot, 'src/components/Settings.jsx'),
  'utf8',
);
const userContext = readFileSync(
  join(frontendRoot, 'src/contexts/UserContext.jsx'),
  'utf8',
);

test('Save Changes reads the four profile fields and calls updateProfile', () => {
  assert.match(settings, /updateProfile/);
  assert.match(settings, /onSubmit=\{saveProfile\}/);
  assert.match(settings, /await updateProfile\(profileFromForm\(/);
  assert.match(settings, /name="name"/);
  assert.match(settings, /name="email"/);
  assert.match(settings, /name="timezone"/);
  assert.match(settings, /name="use_case"/);
  assert.match(settings, /Save Changes/);
});

test('updateProfile still posts actor.update_profile and expects Ok User', () => {
  assert.match(userContext, /const result = await actor\.update_profile\(profile\);/);
  assert.match(userContext, /if \('Ok' in result\)/);
  assert.match(userContext, /updateProfile,/);
});

test('email becomes candid opt text', () => {
  assert.deepEqual(emailOpt(''), []);
  assert.deepEqual(emailOpt('  '), []);
  assert.deepEqual(emailOpt('brent@example.com'), ['brent@example.com']);
});

test('the form payload keeps created_at and the four fields', () => {
  const createdAt = 1_700_000_000_000_000_000n;
  assert.deepEqual(
    profileFromFields({
      name: '  Brent  ',
      email: 'brent@example.com',
      timezone: 'America/Denver',
      useCase: 'workshop',
      createdAt,
    }),
    {
      name: 'Brent',
      email: ['brent@example.com'],
      timezone: 'America/Denver',
      use_case: 'workshop',
      created_at: createdAt,
    },
  );
});

test('a stored timezone outside the short list stays selectable', () => {
  const rows = timezoneChoices('America/Phoenix');
  assert.equal(rows.at(-1).value, 'America/Phoenix');
  assert.equal(timezoneChoices('America/Denver').length, 5);
});
