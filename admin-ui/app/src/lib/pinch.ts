/** Where a picture stands in its frame: how large, and moved by how much. */
export interface Placed {
  scale: number;
  x: number;
  y: number;
}

/** A finger, or the middle between two, measured from the frame's corner. */
export interface Point {
  x: number;
  y: number;
}

/** The sizes a picture is drawn at, against the one that fits its frame. */
export enum Zoom {
  Fitted = 1,
  Tapped = 2.5,
  Largest = 5,
}

/** What two taps have to keep to, in milliseconds and pixels, to be one. */
enum Tap {
  Within = 300,
  Near = 24,
}

const between = (low: number, value: number, high: number) => Math.min(Math.max(value, low), high);
export const middle = (points: Point[]): Point => ({
  x: points.reduce((sum, at) => sum + at.x, 0) / points.length,
  y: points.reduce((sum, at) => sum + at.y, 0) / points.length,
});
export const apart = ([first, second]: Point[]) => (first && second ? Math.hypot(first.x - second.x, first.y - second.y) : 0);

/** The fingers on one picture: two zoom it, one moves it once it is larger
 * than its frame, and two quick taps switch between fitted and enlarged. */
export class Pinch {
  #now: Placed = { scale: Zoom.Fitted, x: 0, y: 0 };
  #from: { placed: Placed; fingers: Point[] } = { placed: this.#now, fingers: [] };
  #tapped: { at: Point; time: number } | null = null;
  #still = false;

  get placed(): Placed {
    return this.#now;
  }

  get enlarged(): boolean {
    return this.#now.scale > Zoom.Fitted;
  }

  /** The fingers on the picture changed: what follows is measured from here. */
  hold(fingers: Point[]): void {
    this.#still = fingers.length === 1 && this.#from.fingers.length === 0;
    this.#from = { placed: this.#now, fingers };
  }

  /** The fingers moved. Says whether the picture took it, or the page may. */
  move(fingers: Point[], frame: { width: number; height: number }): boolean {
    const { placed, fingers: before } = this.#from;
    if (fingers.length === 0 || fingers.length !== before.length) return false;
    const [was, is] = [middle(before), middle(fingers)];
    if (Math.hypot(is.x - was.x, is.y - was.y) > Tap.Near) this.#still = false;
    if (fingers.length === 1 && !this.enlarged) return false;
    const grown = fingers.length === 1 ? 1 : apart(fingers) / Math.max(apart(before), 1);
    this.#place(placed, was, is, placed.scale * grown, frame);
    return true;
  }

  /** The last finger left at `at`. Says whether it was the second of two taps. */
  release(at: Point, time: number, frame: { width: number; height: number }): boolean {
    const first = this.#tapped;
    const tap = this.#still;
    this.hold([]);
    this.#tapped = tap ? { at, time } : null;
    if (!tap || first === null || time - first.time > Tap.Within) return false;
    if (Math.hypot(at.x - first.at.x, at.y - first.at.y) > Tap.Near) return false;
    this.#tapped = null;
    this.#place(this.#now, at, at, this.enlarged ? Zoom.Fitted : Zoom.Tapped, frame);
    return true;
  }

  /** Draw at `scale`, with what was under `was` now under `is`, and no gap
   * between the picture and the frame's edges. */
  #place(from: Placed, was: Point, is: Point, scale: number, frame: { width: number; height: number }): void {
    const next = between(Zoom.Fitted, scale, Zoom.Largest);
    const along = (start: number, before: number, now: number, side: number) =>
      between(side * (1 - next), now - ((before - start) / from.scale) * next, 0);
    this.#now = { scale: next, x: along(from.x, was.x, is.x, frame.width), y: along(from.y, was.y, is.y, frame.height) };
  }
}
