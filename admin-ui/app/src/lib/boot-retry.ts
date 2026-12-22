/* Loads the page again when one of its start-up scripts was lost on the way.
 *
 * A page's module script draws nothing unless every file it imports arrives.
 * When a request for one of them is dropped, the script tag gets an error
 * event and the window stays blank until someone reloads it. */

enum Retry {
  Key = "losos.boot-retry",
  /** One reload in this time, so a box that is really broken cannot loop. */
  PauseMs = 30_000,
}

/** Watch the page's own scripts. Runs before they are parsed. */
export function retryLostScripts(): void {
  window.addEventListener(
    "error",
    (event) => {
      const lost = event.target;
      if (!(lost instanceof HTMLScriptElement) || lost.type !== "module") return;
      try {
        const last = Number(window.sessionStorage.getItem(Retry.Key) ?? 0);
        if (Date.now() - last < Retry.PauseMs) return;
        window.sessionStorage.setItem(Retry.Key, String(Date.now()));
      } catch {
        return; // Without storage nothing would stop a loop.
      }
      window.location.reload();
    },
    true, // A resource's error does not bubble.
  );
}
