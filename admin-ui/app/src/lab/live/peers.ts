/* Who else is in a diagram's room, read from the room's awareness: each
 * person's name, colour and picture, where their pointer is and what they
 * have picked. Anything another tab sends is checked before it is drawn. */

import type { PresenceUser } from "@/cloud/collab/cursors";
import { ACCENTS, accentFor, nameOf } from "@/cloud/collab/people";

export interface Peer {
  client: number;
  user: PresenceUser;
  /** Where their pointer is on the canvas, in canvas units. */
  pointer: { x: number; y: number } | null;
  /** The cards and arrows they have picked. */
  sel: string[];
}

function readPointer(v: unknown): { x: number; y: number } | null {
  const p = v as { x?: unknown; y?: unknown } | null;
  return p && typeof p.x === "number" && typeof p.y === "number" && Number.isFinite(p.x) && Number.isFinite(p.y) ? { x: p.x, y: p.y } : null;
}

/* A picture is only ever a path on the box, never another site's address. */
function readUser(v: unknown): PresenceUser | null {
  const u = v as Partial<PresenceUser> | null;
  if (!u || typeof u.name !== "string" || typeof u.address !== "string") return null;
  const accent = (ACCENTS as readonly string[]).includes(u.accent ?? "") ? u.accent! : accentFor(nameOf(u.address));
  return { name: u.name.slice(0, 80), address: u.address.slice(0, 200), accent, picture: typeof u.picture === "string" && /^\/(?!\/)/.test(u.picture) ? u.picture : null };
}

/** Everyone the awareness states name, this tab too. */
export function readPeers(states: Map<number, Record<string, unknown>>): Peer[] {
  const out: Peer[] = [];
  states.forEach((st, client) => {
    const user = readUser(st["user"]);
    if (!user) return;
    const raw = st["sel"];
    const sel = Array.isArray(raw) ? raw.filter((x): x is string => typeof x === "string").slice(0, 500) : [];
    out.push({ client, user, pointer: readPointer(st["pointer"]), sel });
  });
  return out;
}
