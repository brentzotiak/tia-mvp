/**
 * Payload shape for `vst_save`: chain + presets + song together so kits and
 * step edits stay with the rack across reload.
 */

export function rackSavePayload(chain, presets, song) {
  return {
    chain: Array.isArray(chain) ? chain : [],
    presets: Array.isArray(presets) ? presets : [],
    song: song || null,
  };
}
