/**
 * Software Center open commands from Chat / take_ui_command.
 * Ready tiles replace the open surface; needs/unknown/software clear it
 * so a gated Excel or Image Editor ask cannot leave Music Studio stuck open.
 */

/**
 * @param {string | null | undefined} command
 * @returns {string | null} surface id after `open:`, or null
 */
export function surfaceFromOpenCommand(command) {
  if (!command || typeof command !== 'string' || !command.startsWith('open:')) return null;
  const surface = command.split(':')[1];
  return surface && surface.trim() ? surface.trim() : null;
}

/**
 * Which tile to show. `null` means the Software Center grid (clear previous).
 * @param {string | null | undefined} id
 * @param {Record<string, unknown>} [surfaces] ready surface component map
 * @returns {string | null}
 */
export function honourSoftwareOpen(id, surfaces = {}) {
  const key = String(id || '').trim();
  if (!key || key === 'software' || key === 'software_center') return null;
  if (Object.prototype.hasOwnProperty.call(surfaces, key) && surfaces[key]) {
    return key;
  }
  // Needs / unknown: clear the previous tile so the grid shows the lock.
  return null;
}

/**
 * Park + dispatch so SoftwareCenter replaces whatever is open.
 * @param {string} surface
 */
export function requestSoftwareOpen(surface) {
  const id = String(surface || '').trim();
  if (!id) return;
  try {
    localStorage.setItem('tia.software.open', id);
  } catch {
    /* storage blocked */
  }
  if (typeof window !== 'undefined') {
    window.dispatchEvent(new CustomEvent('tia-open-surface', { detail: id }));
  }
}
