/* Keeps the lazily loaded chunks of the pages a person has opened, so those
 * pages open offline too.
 *
 * The service worker precaches the shell: the documents and what they load
 * before drawing. A route's own chunk (Home, Settings, ...) is loaded lazily
 * afterwards, and on the first visit the service worker is not in control
 * yet, so that request never passes through it and is not cached. Once the
 * worker controls the page, this asks it to fetch and keep every same-origin
 * static file the page has loaded (scripts, styles, fonts, images, wasm).
 * Files are content-hashed, so a kept copy is never stale. */

const STATIC = /^\/(assets|pwa)\//;

function loadedStaticFiles(): string[] {
  const out = new Set<string>();
  for (const entry of performance.getEntriesByType("resource")) {
    let url: URL;
    try {
      url = new URL(entry.name);
    } catch {
      continue;
    }
    if (url.origin !== window.location.origin) continue;
    if (STATIC.test(url.pathname) || url.pathname === "/theme-boot.js") out.add(url.pathname);
  }
  return [...out];
}

let scheduled: number | undefined;

function send(): void {
  const controller = navigator.serviceWorker.controller;
  if (controller === null) return;
  const urls = loadedStaticFiles();
  if (urls.length > 0) controller.postMessage({ type: "losos-cache-static", urls });
}

function soon(): void {
  if (scheduled !== undefined) window.clearTimeout(scheduled);
  scheduled = window.setTimeout(() => {
    scheduled = undefined;
    send();
  }, 1500);
}

/** Start watching. Does nothing where service workers are unavailable. */
export function warmOfflineCache(): void {
  if (typeof navigator === "undefined" || !("serviceWorker" in navigator)) return;
  void navigator.serviceWorker.ready
    .then(() => {
      soon();
      navigator.serviceWorker.addEventListener("controllerchange", soon);
      // Later lazy chunks, as the person moves between pages.
      if (typeof PerformanceObserver === "function") {
        try {
          new PerformanceObserver(soon).observe({ type: "resource", buffered: false });
        } catch {
          /* older engine: the first pass is all */
        }
      }
    })
    .catch(() => undefined);
}
