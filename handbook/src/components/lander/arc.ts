import {mix} from './math';

export type Point = {x: number; y: number};
export type Spot = Point & {turn: number};

/** A throw through the air: a little up first, then down to `to`. `turn` is
 * the way it heads, in radians. */
export class Arc {
  readonly #rise = 0.3;
  get rise() { return this.#rise; }

  readonly #from: Point;
  get from() { return this.#from; }
  readonly #to: Point;
  get to() { return this.#to; }
  constructor(
    from: Point,
    to: Point,
  ) {
    this.#from = from;
    this.#to = to;
  }

  at(part: number): Spot {
    const {from, to, rise} = this;
    const [wide, tall] = [to.x - from.x, to.y - from.y];
    return {
      x: mix(from.x, to.x, part),
      y: from.y + tall * part * (part * (1 + rise) - rise),
      turn: Math.atan2(tall * (2 * part * (1 + rise) - rise), wide),
    };
  }
}
