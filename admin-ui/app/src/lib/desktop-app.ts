/* The box's pages inside the LosOS app on a computer: the app marks its
 * window (admin-ui/app/src-tauri/src/frame.js) and takes one address as
 * the way to its own setup page. A page can do no more than open it. */

/** True in the LosOS app, where it can run `losos` on this computer. */
export function inDesktopApp(): boolean {
  return (globalThis as { __LOSOS_APP__?: { setUp?: boolean } }).__LOSOS_APP__?.setUp === true;
}

/** True in the LosOS app's window, on a computer or a phone. */
export function inLososApp(): boolean {
  return "__LOSOS_APP__" in globalThis;
}

/** The app, where it gives the slides of a presentation a window of their
 * own on a second screen (src-tauri/src/slides.rs). */
export function appSlides(): { slidesOver: () => void } | null {
  const app = (globalThis as { __LOSOS_APP__?: { slidesOver?: () => void } }).__LOSOS_APP__;
  return app?.slidesOver === undefined ? null : { slidesOver: app.slidesOver };
}

/** Open the app's setup page. The app stops the page load itself. */
export function openDesktopSetup(): void {
  window.location.assign("/losos-app/setup");
}
