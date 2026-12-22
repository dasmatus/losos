/* The box's pages inside the LosOS app on a computer: the app marks its
 * window (admin-ui/app/src-tauri/src/bridge.rs) and takes one address as
 * the way to its own setup page. A page can do no more than open it. */

/** True in the LosOS app, where it can run `losos` on this computer. */
export function inDesktopApp(): boolean {
  return (globalThis as { __LOSOS_APP__?: boolean }).__LOSOS_APP__ === true;
}

/** Open the app's setup page. The app stops the page load itself. */
export function openDesktopSetup(): void {
  window.location.assign("/losos-app/setup");
}
