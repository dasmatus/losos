/* Which card shows its arrow dots while the pointer moves over the canvas.
 * The dots stand outside the card, so a card keeps them until the pointer
 * is further away than they are: on the way from the card to a dot there
 * is only canvas, an arrow or a group under the pointer. */

import type { DiagramStore } from "../store";
import type { Point } from "./drags";

/** How far from a card its dots stay up, in screen points: past their edge. */
enum Near {
  Reach = 24,
}

function near(s: DiagramStore, id: string, p: Point): boolean {
  const n = s.node(id);
  const reach = Near.Reach / s.cam.k;
  return !!n && p.x >= n.x - reach && p.y >= n.y - reach && p.x <= n.x + n.width + reach && p.y <= n.y + n.height + reach;
}

/** The hovered card's id, given what is under the pointer and the last one. */
export function hovered(s: DiagramStore, target: Element, p: Point, last: string | null): string | null {
  const el = target.closest("[data-node],[data-of]");
  const id = el?.getAttribute("data-node") ?? el?.getAttribute("data-of");
  if (id && s.node(id)?.type !== "group") return id;
  return last !== null && near(s, last, p) ? last : null;
}
