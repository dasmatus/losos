import {Arc, type Point, type Spot} from './arc';
import {mix} from './math';

/** The way from the logo to the salmon's place in the river: thrown through
 * the air to the surface, then levelling out under it. */
export class Dive {
  readonly #air: Arc;
  get air() { return this.#air; }
  readonly #bend: Point;
  get bend() { return this.#bend; }

  readonly #rest: Point;
  get rest() { return this.#rest; }
  constructor(
    from: Point,
    rest: Point,
    surface: number,
    length: number,
  ) {
    this.#rest = rest;
    const entry = {x: Math.max(rest.x - length * 0.35, mix(from.x, rest.x, 0.5)), y: surface};
    this.#air = new Arc(from, entry);
    const fall = (surface - from.y) * (2 + this.#air.rise);
    this.#bend = {x: Math.min(rest.x, entry.x + ((rest.y - surface) * (entry.x - from.x)) / fall), y: rest.y};
  }

  water(time: number): Spot {
    const {air, bend, rest} = this;
    const part = 1 - (1 - time) ** 2;
    const [first, second] = [this.between(air.to, bend, part), this.between(bend, rest, part)];
    const turn = Math.atan2(second.y - first.y, second.x - first.x);
    return {...this.between(first, second, part), turn};
  }

  between(from: Point, to: Point, part: number): Point {
    return {x: mix(from.x, to.x, part), y: mix(from.y, to.y, part)};
  }
}
