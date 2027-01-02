/* The fingers on a touchscreen's canvas. One is a press like any other
 * (gestures.ts); two zoom the canvas round the point between them and carry
 * it along, and nothing else happens until all of them are up again. */

import { apart, middle } from "@/lib/pinch";
import type { Camera } from "../camera";
import type { Point } from "./drags";

export class Fingers {
  readonly #down = new Map<number, Point>();
  #pinched = false;

  /** Whether any finger is on the canvas. */
  get touching(): boolean {
    return this.#down.size > 0;
  }

  /** Another finger went down. Says whether the canvas is now pinched. */
  put(id: number, at: Point): boolean {
    this.#down.set(id, at);
    if (this.#down.size > 1) this.#pinched = true;
    return this.#pinched;
  }

  /** A finger moved. Says whether it was one of a pinch. */
  move(id: number, at: Point, camera: Camera): boolean {
    if (!this.#down.has(id)) return false;
    const before = this.#two();
    this.#down.set(id, at);
    const after = this.#two();
    if (before.length === 2) {
      const [was, is] = [middle(before), middle(after)];
      camera.pan(is.x - was.x, is.y - was.y);
      camera.zoomAt(is.x, is.y, Math.max(apart(after), 1) / Math.max(apart(before), 1));
    }
    return this.#pinched;
  }

  /** A finger left. Says whether it was one of a pinch. */
  lift(id: number): boolean {
    const was = this.#down.delete(id) && this.#pinched;
    if (!this.touching) this.#pinched = false;
    return was;
  }

  #two(): Point[] {
    return [...this.#down.values()].slice(0, 2);
  }
}
