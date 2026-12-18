/* Registers the service worker (/sw.js) that keeps the app shell for when
 * the box cannot be reached.
 *
 * Where service workers do not exist, or the browser refuses the
 * registration (some embedded web views, a private window, a policy), the
 * page carries on as before: nothing here throws, and nothing on the page
 * waits for it. A refusal for the box's certificate is noted (./trust.ts):
 * the page then offers to trust the box instead of installing the app. */

import { noteRegistrationError } from "./trust";

export function registerServiceWorker(): void {
  if (typeof navigator === "undefined" || !("serviceWorker" in navigator)) return;
  const register = (): void => {
    try {
      navigator.serviceWorker.register("/sw.js").catch(noteRegistrationError);
    } catch {
      /* refused outright */
    }
  };
  if (document.readyState === "complete") register();
  else window.addEventListener("load", register, { once: true });
}
