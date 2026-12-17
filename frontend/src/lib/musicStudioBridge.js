/**
 * How Chat / take_ui_command should wake Music Studio.
 *
 * The canister already applied a `vst:` (or parked a kit). The tab only needs
 * to open the studio and fire the matching reload event so the rack or grid
 * re-reads what was saved. Kept pure so the ChatTab contract is testable.
 */

export const MUSIC_STUDIO_SURFACE = 'music_studio';

/** Window events the studio listens for. */
export const BEAT_RELOAD_EVENT = 'tia-beat-reload';
export const VST_RELOAD_EVENT = 'tia-vst-reload';

/**
 * @param {string | null | undefined} command — one-shot from take_ui_command
 * @returns {{ open: string, events: string[], command: string } | null}
 */
export function musicStudioBridge(command) {
  if (!command || typeof command !== 'string') return null;
  const cmd = command.trim();
  if (!cmd) return null;

  if (cmd === 'beat:reload') {
    return {
      open: MUSIC_STUDIO_SURFACE,
      events: [BEAT_RELOAD_EVENT],
      command: cmd,
    };
  }

  if (cmd.startsWith('vst:')) {
    return {
      open: MUSIC_STUDIO_SURFACE,
      events: [VST_RELOAD_EVENT],
      command: cmd,
    };
  }

  // open:music_studio:… (or the old vst_rack id) — refresh both parked kit
  // and rack, because scripture used to collapse either into a bare open.
  if (cmd.startsWith('open:')) {
    const surface = cmd.split(':')[1] || '';
    if (surface === MUSIC_STUDIO_SURFACE || surface === 'vst_rack') {
      return {
        open: MUSIC_STUDIO_SURFACE,
        events: [BEAT_RELOAD_EVENT, VST_RELOAD_EVENT],
        command: cmd,
      };
    }
  }

  return null;
}
