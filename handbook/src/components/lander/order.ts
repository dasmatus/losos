import {noise} from './math';

/* In which order the cells of the flood and of the apps' screens turn. */

/** A share of the flood at which a cell fills: the lower, the sooner. */
export const floodLate = (x: number, y: number, rows: number): number =>
  noise(x + 3, y + 9) * 0.4 + (1 - y / rows) * 0.6;

export enum Side {
  Now,
  Teal,
  DeepTeal,
  Next,
}

/** What the cell of a dissolve shows, `part` of the way from picture
 * `index` to the next. `across` is how far right the cell is, 0 to 1. */
export function cellSide(x: number, y: number, across: number, index: number, part: number): Side {
  const late = noise(x + index * 7, y) * 0.5 + across * 0.36;
  const ripe = (part - late) / 0.14;
  if (ripe <= 0) return Side.Now;
  if (ripe >= 1) return Side.Next;
  return noise(y, x) > 0.4 ? Side.DeepTeal : Side.Teal;
}
