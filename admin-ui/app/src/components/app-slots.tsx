/* The places the LosOS app puts its own buttons in. They are empty, and take
 * no room in a browser: the app's script (src-tauri/src/frame.js) fills
 * them, and styles/app-window.css draws what it puts there. React renders
 * nothing inside, so it leaves what the app added alone. */

/** Where the window's buttons go on Windows and Linux: the window's top
 *  right corner, over every page. */
export function AppWindowSlot() {
  return <div data-losos-app-slot="window" />;
}

/** The space macOS's own buttons stand in, at its top left. `strip` is the
 *  one across the top of a window too narrow for the sidebar. */
export function AppWindowSpace({ strip = false }: { strip?: boolean }) {
  return <div data-losos-app-space="" data-strip={strip ? "" : undefined} />;
}

/** Where the app's own actions and its sync status go. */
export function AppActionsSlot() {
  return <div data-losos-app-slot="actions" />;
}
