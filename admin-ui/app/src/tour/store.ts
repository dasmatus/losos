/* Whether the tour is showing, and whether this browser still owes it.
 *
 * The owner's tour opens once, right after the setup wizard: the shell
 * calls `startTour()` from the wizard's `onDone`, which also writes
 * "pending" to localStorage so a reload while it is up brings it back.
 * Anyone else is owed their own tour the first time they sign in to this
 * browser (`welcome`), under a key of their own, so the owner having seen
 * theirs here does not spare a member theirs. Finishing it or skipping it
 * writes "seen", and nothing opens it by itself again; the About pane and
 * the menu under a person's name open it on request.
 *
 * Per browser on purpose. The flag is a convenience, not a record: an owner
 * who signs in from a second laptop is not shown the tour unasked, and a
 * browser that refuses storage just never reopens it after a reload. Same
 * store shape as lib/theme.ts, so useSyncExternalStore can bind it. */

const KEY = "losos-tour";

function read(key = KEY): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function write(value: "pending" | "seen", key = KEY): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // Storage refused (a private window): the tour still opens and closes,
    // it just will not survive a reload.
  }
}

let open = typeof window !== "undefined" && read() === "pending";
/** The person `welcome` opened it for, whose own key closing it marks. */
let owedTo: string | null = null;
const listeners = new Set<() => void>();

function set(next: boolean): void {
  if (next === open) return;
  open = next;
  for (const listener of listeners) listener();
}

export function subscribeTour(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function isTourOpen(): boolean {
  return open;
}

/** The wizard has just finished: show the tour, and keep owing it until it is closed. */
export function startTour(): void {
  write("pending");
  set(true);
}

/** Open it again on request (the About pane). */
export function openTour(): void {
  set(true);
}

/** Someone other than the owner signed in: open their tour if this browser
 *  still owes it to them, and until they close it. */
export function welcome(name: string): void {
  const key = `${KEY}:${name}`;
  if (read(key) === "seen") return;
  owedTo = key;
  write("pending", key);
  set(true);
}

/** Take the tour again, from the menu under a person's name: owed until
 *  closed, so it opens on the page the menu goes to even after a reload.
 *  `member` is someone other than the owner, by name. */
export function takeTour(member: string | null): void {
  owedTo = member === null ? null : `${KEY}:${member}`;
  write("pending", owedTo ?? KEY);
  set(true);
}

/** Finished or skipped: it does not open by itself again in this browser. */
export function closeTour(): void {
  if (owedTo !== null) write("seen", owedTo);
  else write("seen");
  owedTo = null;
  set(false);
}
