/* The places the LosOS app puts its own buttons in. They are empty, and take
 * no room in a browser: the app's script (src-tauri/src/frame.js) fills
 * them, and styles/app-window.css draws what it puts there. React renders
 * nothing inside, so it leaves what the app added alone. */

/** Where the window's buttons go on Windows and Linux: the window's top
 *  corners, over every page. A Linux desktop's setting picks the side. */
export function AppWindowSlot() {
  return (
    <>
      <div data-losos-app-slot="window-left" />
      <div data-losos-app-slot="window" />
    </>
  );
}

/** The space for buttons at the top left, macOS's own among them. `strip` is the
 *  one across the top of a window too narrow for the sidebar. */
export function AppWindowSpace({ strip = false }: { strip?: boolean }) {
  return <div data-losos-app-space="" data-strip={strip ? "" : undefined} />;
}

/** Where the app's own actions go: the Overview and Settings › Your account. */
export function AppActionsSlot() {
  return <div data-losos-app-slot="actions" className="lg:col-span-2" />;
}

/** Where the state of `losos sync` goes, in Settings › Your account, or at the
 *  sidebar's foot for someone without that page, as with the spare key. */
export function AppSyncSlot() {
  return <div data-losos-app-slot="sync" />;
}
