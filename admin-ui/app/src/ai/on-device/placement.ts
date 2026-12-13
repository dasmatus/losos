/* The per-device preference: where AI features run, remembered in
 * localStorage key "losos.ai.placement" on this device only. */

import type { Placement } from "./route";

export const PLACEMENT_KEY = "losos.ai.placement";

const PLACEMENTS: readonly Placement[] = ["auto", "device", "box"];

export function isPlacement(value: unknown): value is Placement {
  return typeof value === "string" && (PLACEMENTS as readonly string[]).includes(value);
}

/* The saved preference, `auto` when there is none or it is not one we know. */
export function readPlacement(): Placement {
  let saved: string | null = null;
  try {
    saved = globalThis.localStorage?.getItem(PLACEMENT_KEY) ?? null;
  } catch {
    // Private windows and blocked site data refuse localStorage.
  }
  return isPlacement(saved) ? saved : "auto";
}

export function writePlacement(placement: Placement): void {
  try {
    globalThis.localStorage?.setItem(PLACEMENT_KEY, placement);
  } catch {
    // Private windows and blocked site data refuse localStorage.
  }
  emit();
}

const listeners = new Set<() => void>();

function emit(): void {
  for (const listener of listeners) listener();
}

/* Fires `listener` on every change made through `writePlacement`, and on
 * `storage` events from other tabs; returns an unsubscribe. */
export function subscribePlacement(listener: () => void): () => void {
  listeners.add(listener);
  const onStorage = (ev: StorageEvent): void => {
    if (ev.key === null || ev.key === PLACEMENT_KEY) listener();
  };
  globalThis.addEventListener?.("storage", onStorage);
  return () => {
    listeners.delete(listener);
    globalThis.removeEventListener?.("storage", onStorage);
  };
}
