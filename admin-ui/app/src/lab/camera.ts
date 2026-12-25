/* The camera over the canvas: an offset in screen pixels and a scale.
 * A point on the canvas (x, y) is drawn at (x * k + camera x, y * k + camera y). */

import type { Rect } from "./core";

export interface Cam {
  x: number;
  y: number;
  k: number;
}

/** How far in and out the canvas zooms, and the margin round a fit. */
enum Zoom {
  Min = 0.1,
  Max = 4,
  Margin = 80,
}

export class Camera {
  #cam: Cam = { x: 0, y: 0, k: 1 };
  get cam() { return this.#cam; }
  /** The canvas's size on screen, measured by the stage. */
  #width = 0;
  get width() { return this.#width; }
  set width(value: number) { this.#width = value; }
  #height = 0;
  get height() { return this.#height; }
  set height(value: number) { this.#height = value; }

  constructor(private readonly changed: () => void) {}

  set(cam: Cam): void {
    this.#cam = cam;
    this.changed();
  }

  /** The canvas point under a point of the stage. */
  toCanvas(sx: number, sy: number): { x: number; y: number } {
    const c = this.#cam;
    return { x: (sx - c.x) / c.k, y: (sy - c.y) / c.k };
  }

  /** The middle of what is on screen, in canvas units. */
  centre(): { x: number; y: number } {
    return this.toCanvas(this.#width / 2, this.#height / 2);
  }

  /** Zooms by `factor` keeping the stage point (mx, my) still. */
  zoomAt(mx: number, my: number, factor: number): void {
    const c = this.#cam;
    const k = Math.max(Zoom.Min, Math.min(Zoom.Max, c.k * factor));
    this.set({ k, x: mx - (mx - c.x) * (k / c.k), y: my - (my - c.y) * (k / c.k) });
  }

  /** Zooms round the middle of the stage. */
  zoomBy(factor: number): void {
    this.zoomAt(this.#width / 2, this.#height / 2, factor);
  }

  /** Back to 100 %, round the middle. */
  actualSize(): void {
    this.zoomBy(1 / this.#cam.k);
  }

  pan(dx: number, dy: number): void {
    this.set({ ...this.#cam, x: this.#cam.x + dx, y: this.#cam.y + dy });
  }

  /** Shows every rectangle given; an empty canvas at 1:1 round the origin. */
  fit(rects: readonly Rect[]): void {
    const { width, height } = this;
    if (!width) return;
    if (rects.length === 0) {
      this.set({ x: width / 2, y: height / 2, k: 1 });
      return;
    }
    const m = Zoom.Margin;
    const minX = Math.min(...rects.map((n) => n.x)) - m;
    const minY = Math.min(...rects.map((n) => n.y)) - m;
    const maxX = Math.max(...rects.map((n) => n.x + n.width)) + m;
    const maxY = Math.max(...rects.map((n) => n.y + n.height)) + m;
    const k = Math.max(Zoom.Min, Math.min(1, width / (maxX - minX), height / (maxY - minY)));
    this.set({ k, x: (width - (maxX - minX) * k) / 2 - minX * k, y: (height - (maxY - minY) * k) / 2 - minY * k });
  }
}
