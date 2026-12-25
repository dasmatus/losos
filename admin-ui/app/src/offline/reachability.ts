/* Whether this browser can reach the box.
 *
 * navigator.onLine only says whether the device has a network; a laptop on a
 * Wi-Fi without the box, or a box that is off, still reads online. So the box
 * is asked: GET /api/health with cache: no-store. Any HTTP answer, even a 401,
 * means the box is reachable. Only a failed request (or none within the
 * timeout) means it is not.
 *
 * Checked on load, on the browser's online/offline events, when the tab
 * comes back into view, and every 30 s while it is unreachable, so the
 * offline banner goes by itself once the box answers again. */

export type Reach = "unknown" | "online" | "offline";

const PROBE = "/api/health";
const TIMEOUT_MS = 4000;
const RETRY_MS = 30_000;

let reach: Reach = "unknown";
let started = false;
let timer: number | undefined;
let inflight: Promise<Reach> | null = null;
const listeners = new Set<() => void>();

export function getReach(): Reach {
  return reach;
}

export function subscribeReach(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

function setReach(next: Reach): void {
  if (next === reach) return;
  reach = next;
  for (const fn of listeners) fn();
  schedule();
}

function schedule(): void {
  if (timer !== undefined) window.clearTimeout(timer);
  timer = undefined;
  if (reach === "offline") timer = window.setTimeout(() => void probeBox(), RETRY_MS);
}

export function probeBox(): Promise<Reach> {
  if (inflight !== null) return inflight;
  if (navigator.onLine === false) {
    setReach("offline");
    return Promise.resolve(reach);
  }
  inflight = (async () => {
    const controller = new AbortController();
    const timeout = window.setTimeout(() => controller.abort(), TIMEOUT_MS);
    try {
      await fetch(PROBE, { method: "GET", cache: "no-store", credentials: "same-origin", signal: controller.signal });
      // The network may have gone while the box was answering.
      setReach(navigator.onLine === false ? "offline" : "online");
    } catch {
      setReach("offline");
    } finally {
      window.clearTimeout(timeout);
      inflight = null;
    }
    return reach;
  })();
  return inflight;
}

/** Start watching. Safe to call more than once. */
export function startReachability(): void {
  if (started || typeof window === "undefined") return;
  started = true;
  window.addEventListener("online", () => void probeBox());
  window.addEventListener("offline", () => setReach("offline"));
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") void probeBox();
  });
  void probeBox();
}
