/* Whether the page is in the LosOS app's own window, which has no title bar.
 *
 * nginx knows the app by its user agent and answers it with the cookie
 * `losos_app` (modules/app-window.nix): `page` where the page holds the
 * window's buttons at its top right, `left` or `both` where a Linux desktop
 * wants them there, `system` where macOS draws its own at the top left. The cookie becomes `data-losos-app` on <html>, which
 * styles/app-window.css makes the space by. A browser gets neither. */

/** What `cookies` say about the window; undefined in a browser. */
export function appWindow(cookies: string): string | undefined {
  return /(?:^|;\s*)losos_app=(page|left|both|system)(?:;|$)/.exec(cookies)?.[1];
}

/** Mark the page before its first paint. */
export function applyAppWindow(): void {
  const window = appWindow(document.cookie);
  if (window !== undefined) document.documentElement.dataset.lososApp = window;
}
