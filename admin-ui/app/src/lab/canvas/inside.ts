import type { Rect } from "../core";

/** Whether `a` lies wholly in `b`: a card in a group. */
export function inside(a: Rect, b: Rect): boolean {
  return a.x >= b.x && a.y >= b.y && a.x + a.width <= b.x + b.width && a.y + a.height <= b.y + b.height;
}
