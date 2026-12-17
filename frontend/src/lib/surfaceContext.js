/**
 * Where the person is looking in the app — tab + Software Center surface +
 * optional browser page. Sent with every chat turn so the canister's `active`
 * matches the chrome, not only the last `open_for` she ran herself.
 */

export const SOFTWARE_SURFACE_KEY = 'tia.software.surface';

/** @param {string} [pathname] */
export function tabFromPath(pathname) {
  const path = String(pathname || '');
  if (path.includes('/app/browser')) return 'browser';
  if (path.includes('/app/files')) return 'files';
  if (path.includes('/app/software')) return 'software';
  if (path.includes('/app/scripture')) return 'scripture';
  if (path.includes('/app/chat')) return 'chat';
  return 'chat';
}

/** Current Software Center tile, if any. */
export function readSoftwareSurface() {
  try {
    return localStorage.getItem(SOFTWARE_SURFACE_KEY) || '';
  } catch {
    return '';
  }
}

export function writeSoftwareSurface(id) {
  try {
    if (id) localStorage.setItem(SOFTWARE_SURFACE_KEY, id);
    else localStorage.removeItem(SOFTWARE_SURFACE_KEY);
  } catch {
    /* storage blocked */
  }
}

/**
 * @param {{ pathname?: string, surface?: string | null, page?: string | null }} [opts]
 * @returns {{ tab: string, surface: string, page: string }}
 */
export function currentSurfaceContext(opts = {}) {
  const pathname =
    opts.pathname ||
    (typeof window !== 'undefined' ? window.location.pathname : '');
  const tab = tabFromPath(pathname);
  let surface = opts.surface != null ? String(opts.surface) : readSoftwareSurface();
  if (tab !== 'software') surface = '';
  const page = opts.page != null ? String(opts.page || '') : '';
  return { tab, surface, page };
}

/**
 * Candid meta rows for `send_message`.
 * @param {{ tab?: string, surface?: string, page?: string } | null | undefined} ctx
 * @returns {{ key: string, value: string }[]}
 */
export function chatMetaFromContext(ctx) {
  if (!ctx) return [];
  const meta = [];
  if (ctx.tab) meta.push({ key: 'tab', value: String(ctx.tab) });
  if (ctx.surface) meta.push({ key: 'surface', value: String(ctx.surface) });
  if (ctx.page) meta.push({ key: 'page', value: String(ctx.page) });
  return meta;
}
