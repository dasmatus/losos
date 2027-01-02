import type { Fleet } from "@/graph/manage/fleet-types";

/* When the gateway offers to take its boxes into the mesh, and which of them
 * the administrator has already put off in this browser. */

enum Stored {
  Key = "losos-mesh-put-off",
}

export function putOffBoxes(): string[] {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(Stored.Key) ?? "[]");
    return Array.isArray(kept) ? kept.filter((id) => typeof id === "string") : [];
  } catch {
    return [];
  }
}

export function putOff(boxes: string[]): string[] {
  try {
    localStorage.setItem(Stored.Key, JSON.stringify(boxes));
  } catch {
    // A private window may refuse; the offer stays away until a reload.
  }
  return boxes;
}

export interface Offer {
  boxes: string[];
  /** The one box that connected since the offer was put off. */
  fresh: string | null;
}

/** None while there is no box, the mesh is on, or it was turned off here on
 *  purpose, and none for boxes it was already put off for. */
export function offerOf({ options, boxes }: Fleet, passed: readonly string[]): Offer | null {
  const mesh = options.find((option) => option.name === "cluster.enable");
  if (mesh === undefined || mesh.decided || (mesh.set === "true" && !mesh.mixed)) return null;
  const all = boxes.map((box) => box.id);
  const fresh = all.filter((id) => !passed.includes(id));
  if (fresh.length === 0) return null;
  return { boxes: all, fresh: fresh.length === 1 ? (fresh[0] ?? null) : null };
}
