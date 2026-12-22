/* Whether the page is in the LosOS app's own window, which has no title bar.
 *
 * nginx knows the app by its user agent and answers it with the cookie
 * `losos_app` (modules/app-window.nix): `page` where the page holds the
 * window's buttons, `system` where macOS draws its own over the page's top
 * left corner. The cookie becomes `data-losos-app` on <html>, which
 * styles/app-window.css makes the space by. A browser gets neither. */

/** What `cookies` say about the window; undefined in a browser. */
export function appWindow(cookies: string): string | undefined {
  return /(?:^|;\s*)losos_app=(page|system)(?:;|$)/.exec(cookies)?.[1];
}

/** Mark the page before its first paint. */
export function applyAppWindow(): void {
  const window = appWindow(document.cookie);
  if (window !== undefined) document.documentElement.dataset.lososApp = window;
}
