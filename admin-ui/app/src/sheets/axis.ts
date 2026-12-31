/* Where the rows or the columns of the grid lie, in pixels. Nearly all of
 * them have one size, so only the others are kept, and a sheet of 100,000
 * rows costs no more than a short one. */

export class Axis {
  readonly #count: number;
  readonly #size: number;
  /** The indexes with a size of their own, in order. */
  readonly #own: number[];
  /** How much the first n of those add to the usual size. */
  readonly #extra: number[];

  constructor(count: number, size: number, own: ReadonlyMap<number, number>) {
    this.#count = count;
    this.#size = size;
    this.#own = [...own.keys()].filter((index) => index < count).sort((a, b) => a - b);
    this.#extra = [0];
    for (const index of this.#own) this.#extra.push(this.#extra.at(-1)! + own.get(index)! - size);
  }

  get count(): number {
    return this.#count;
  }

  /** The pixel an index starts at. */
  offset(index: number): number {
    let low = 0;
    let high = this.#own.length;
    while (low < high) {
      const mid = (low + high) >> 1;
      if (this.#own[mid]! < index) low = mid + 1;
      else high = mid;
    }
    return index * this.#size + this.#extra[low]!;
  }

  sizeOf(index: number): number {
    return this.offset(index + 1) - this.offset(index);
  }

  get total(): number {
    return this.offset(this.#count);
  }

  /** The index at a pixel. */
  at(pixel: number): number {
    let low = 0;
    let high = this.#count - 1;
    while (low < high) {
      const mid = (low + high + 1) >> 1;
      if (this.offset(mid) <= pixel) low = mid;
      else high = mid - 1;
    }
    return Math.max(low, 0);
  }

  /** The indexes that cover `length` pixels from `start`, with a few to
   *  spare: both ends lie on a multiple of `step`, so a small scroll draws
   *  nothing new. The second is not included. */
  span(start: number, length: number, step: number): [number, number] {
    const from = Math.floor(this.at(start) / step) * step;
    const to = Math.ceil((this.at(start + length) + 1) / step) * step;
    return [from, Math.min(to, this.#count)];
  }

  /** The pixels before `from` that `drawn` leaves out. */
  skipped(from: number, drawn: readonly number[]): number {
    let left = this.offset(from);
    for (const index of drawn) if (index < from) left -= this.sizeOf(index);
    return left;
  }
}

/** The indexes from `from` up to `to`, and the others wanted, in order. */
export function drawn([from, to]: readonly [number, number], others: Iterable<number>): number[] {
  const all = new Set<number>(others);
  for (let index = from; index < to; index++) all.add(index);
  return [...all].sort((a, b) => a - b);
}
