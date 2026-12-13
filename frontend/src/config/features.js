// Feature switches for the front end.
//
// Voice is off until the TTS/STT bridge is running again: the mic button used to
// open a permission prompt and then fail against a retired service, and the
// speak-back path posts to the same dead endpoint. Both are hidden rather than
// left to fail in the user's face. Set VITE_VOICE_ENABLED=true at build time
// when the bridge is back — nothing else has to change.
export const VOICE_ENABLED = import.meta.env.VITE_VOICE_ENABLED === 'true';

// Shown where a disabled voice control would be, so nobody wonders where it went.
export const VOICE_OFF_NOTE = 'Voice is off for now — the speech service is being replaced.';
