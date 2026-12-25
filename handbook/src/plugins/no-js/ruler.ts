import type {Point} from '../../components/lander/arc';
import {mix} from '../../components/lander/math';

/** Measures the paths the scenes move things along, as a browser's
 * getPointAtLength does. It knows what those paths are drawn with: M, V, H
 * and one relative curve, q. */
export class Ruler {
  readonly #points: Point[] = [];
  readonly #lengths: number[] = [0];

  constructor(path: string) {
    for (const [, verb, rest] of path.matchAll(/([a-zA-Z])([^a-zA-Z]*)/g)) {
      this.draw(verb, (rest.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number));
    }
  }

  get length(): number {
    return this.#lengths.at(-1)!;
  }

  draw(verb: string, [one, two, three, four]: number[]): void {
    const from = this.#points.at(-1) ?? {x: 0, y: 0};
    if (verb === 'M') this.#points.push({x: one, y: two});
    else if (verb === 'V') this.lineTo({x: from.x, y: one});
    else if (verb === 'H') this.lineTo({x: one, y: from.y});
    else if (verb === 'q') this.curve(from, one, two, three, four);
    else throw new Error(`The no-script build cannot measure a path with ${verb} in it.`);
  }

  curve(from: Point, bendX: number, bendY: number, endX: number, endY: number): void {
    for (let step = 1; step <= 100; step++) {
      const part = step / 100;
      const [bend, end] = [2 * part * (1 - part), part * part];
      this.lineTo({x: from.x + bend * bendX + end * endX, y: from.y + bend * bendY + end * endY});
    }
  }

  lineTo(to: Point): void {
    const from = this.#points.at(-1)!;
    this.#points.push(to);
    this.#lengths.push(this.length + Math.hypot(to.x - from.x, to.y - from.y));
  }

  at(length: number): Point {
    const next = Math.max(1, this.#lengths.findIndex((one) => one >= length));
    const [from, to] = [this.#points[next - 1], this.#points[next]];
    const part = (length - this.#lengths[next - 1]) / (this.#lengths[next] - this.#lengths[next - 1]);
    return {x: mix(from.x, to.x, part), y: mix(from.y, to.y, part)};
  }
}
