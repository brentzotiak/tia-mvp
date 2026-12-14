/**
 * The width of Tia's column beside a page.
 *
 * Brent: "it would be nice to resize chat windows with her." The page keeps the
 * space; this only decides how much of it she gets. Kept here, not in the
 * component, so the limits are testable.
 */

export const MIN_CHAT_WIDTH = 240;
export const MAX_CHAT_WIDTH = 720;
export const DEFAULT_CHAT_WIDTH = 320;

/** How much of the window the page must keep, whatever the person drags. */
const MIN_PAGE_WIDTH = 320;

export function clampChatWidth(px, viewportWidth) {
  const viewport = Number(viewportWidth) || 0;
  const ceiling = Math.max(
    MIN_CHAT_WIDTH,
    Math.min(MAX_CHAT_WIDTH, viewport - MIN_PAGE_WIDTH),
  );
  const value = Number(px);
  if (!Number.isFinite(value)) return Math.min(DEFAULT_CHAT_WIDTH, ceiling);
  return Math.round(Math.min(Math.max(value, MIN_CHAT_WIDTH), ceiling));
}

/** The width that a drag ending at `pointerX` asks for. */
export function widthFromPointer(pointerX, viewportWidth) {
  return clampChatWidth((Number(viewportWidth) || 0) - (Number(pointerX) || 0), viewportWidth);
}

export function readStoredWidth() {
  try {
    const raw = localStorage.getItem('tia.browser.chatWidth');
    return raw ? clampChatWidth(Number(raw), window.innerWidth) : DEFAULT_CHAT_WIDTH;
  } catch {
    return DEFAULT_CHAT_WIDTH;
  }
}

export function storeWidth(px) {
  try {
    localStorage.setItem('tia.browser.chatWidth', String(px));
  } catch {
    /* a browser that refuses storage still resizes for this session */
  }
}
