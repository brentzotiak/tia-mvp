/**
 * Settings → 1 Profile sends a UserProfile to update_profile.
 * Email is candid opt text, so the actor wants [] or [address].
 * created_at is kept from the existing record so a save does not rewrite it.
 */

export const PROFILE_TIMEZONES = [
  { value: 'America/New_York', label: 'Eastern Time (ET)' },
  { value: 'America/Chicago', label: 'Central Time (CT)' },
  { value: 'America/Denver', label: 'Mountain Time (MT)' },
  { value: 'America/Los_Angeles', label: 'Pacific Time (PT)' },
  { value: 'Europe/Zurich', label: 'Switzerland (CET)' },
];

export function emailOpt(email) {
  const trimmed = String(email ?? '').trim();
  return trimmed ? [trimmed] : [];
}

export function timezoneChoices(current) {
  const value = String(current ?? '').trim();
  if (!value || PROFILE_TIMEZONES.some((row) => row.value === value)) {
    return PROFILE_TIMEZONES;
  }
  return [...PROFILE_TIMEZONES, { value, label: value }];
}

export function profileFromFields({ name, email, timezone, useCase, createdAt }) {
  return {
    name: String(name ?? '').trim(),
    email: emailOpt(email),
    timezone: String(timezone ?? '').trim(),
    use_case: String(useCase ?? '').trim(),
    created_at: createdAt ?? BigInt(Date.now() * 1000000),
  };
}

export function profileFromForm(form, createdAt) {
  const data = new FormData(form);
  return profileFromFields({
    name: data.get('name'),
    email: data.get('email'),
    timezone: data.get('timezone'),
    useCase: data.get('use_case'),
    createdAt,
  });
}
