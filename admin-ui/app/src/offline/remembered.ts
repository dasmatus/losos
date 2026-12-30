/* Who was signed in last on this box, in this browser, so the web app can
 * open in offline mode when the box cannot be reached.
 *
 * It holds no secret: the box (the host the page was loaded from) and the
 * sign-in name, plus the little GET /api/me said about what the sidebar
 * draws. It is written whenever GET /api/me names someone, and forgotten on
 * sign-out and whenever the box itself answers that nobody is signed in (a
 * 401). A network failure never forgets it: that is the case it exists for.
 *
 * It grants nothing on the box. Every request to the box still carries the
 * session cookie or the key, and the box refuses them when they are gone. */

import type { Me } from "@/lib/me";

const KEY = "losos.offline.who";

export interface Remembered {
  /** window.location.host when it was written. */
  box: string;
  /** The sign-in name; null for the spare key. */
  user: string | null;
  displayName: string | null;
  spareKey: boolean;
  admin: boolean;
  shared: string[];
}

type Listener = () => void;
const listeners = new Set<Listener>();
let cached: Remembered | null | undefined;

function notify(): void {
  for (const fn of listeners) fn();
}

export function subscribeRemembered(fn: Listener): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

function valid(value: unknown): value is Remembered {
  if (typeof value !== "object" || value === null) return false;
  const v = value as Partial<Remembered>;
  return (
    typeof v.box === "string" &&
    (typeof v.user === "string" || v.user === null) &&
    (typeof v.displayName === "string" || v.displayName === null) &&
    typeof v.spareKey === "boolean" &&
    typeof v.admin === "boolean" &&
    Array.isArray(v.shared)
  );
}

/** The remembered person, only if it was written on this box. */
export function remembered(): Remembered | null {
  if (cached === undefined) {
    cached = null;
    try {
      const raw = window.localStorage.getItem(KEY);
      if (raw !== null) {
        const parsed: unknown = JSON.parse(raw);
        if (valid(parsed) && parsed.box === window.location.host) cached = parsed;
      }
    } catch {
      /* no storage, or not JSON: nobody remembered */
    }
  }
  return cached;
}

export function remember(me: Me): void {
  // Outside a browser (a page rendered on the server, or a check run in
  // Bun) there is no box to remember anyone for.
  if (typeof window === "undefined") return;
  const next: Remembered = {
    user: me.name,
    displayName: me.displayName,
    spareKey: me.spareKey === true,
    admin: me.admin === true,
    shared: [...(me.shared ?? [])],
    box: window.location.host,
  };
  const before = remembered();
  if (before !== null && JSON.stringify(before) === JSON.stringify(next)) return;
  cached = next;
  try {
    window.localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    /* storage refused (a private window): offline mode is not offered */
  }
  notify();
}

/** Forget the remembered person. Synchronous, so it is done before a
 *  sign-out navigates away. */
export function forgetRemembered(): void {
  const had = remembered() !== null;
  cached = null;
  try {
    window.localStorage.removeItem(KEY);
  } catch {
    /* nothing stored */
  }
  if (had) notify();
}
