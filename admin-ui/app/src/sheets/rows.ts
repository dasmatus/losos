/* The rows the grid shows: every number from 1 on, or the ones a filter
 * leaves. Only the rows in the workbook are kept; the others are empty. */

import type { GridRow } from "./types";

enum Height {
  Least = 100,
  /** Empty rows kept after the last one that is written in. */
  Spare = 50,
  /** Empty rows go no further than this. */
  Most = 100_000,
}

/** How many rows to show after `last`, at least `least` of them. */
export function heightOf(last: number, least: number): number {
  return Math.max(last, Math.min(Math.max(Height.Least, last + Height.Spare, least), Height.Most));
}

/** Whether an empty row this far down may be shown. */
export const reachable = (row: number, last: number): boolean => row >= 1 && row <= Math.max(last, Height.Most);

export class Rows {
  readonly #count: number;
  readonly #stored: Map<number, GridRow>;
  readonly #kept: number[] | null;
  readonly #places: Map<number, number>;

  constructor(stored: readonly GridRow[], count: number, kept: number[] | null) {
    this.#stored = new Map(stored.map((row) => [row._row, row]));
    this.#kept = kept;
    this.#places = new Map(kept?.map((row, index) => [row, index]));
    this.#count = kept?.length ?? count;
  }

  get count(): number {
    return this.#count;
  }

  get filtered(): boolean {
    return this.#kept !== null;
  }

  /** The row number at an index. */
  number(index: number): number {
    return this.#kept === null ? index + 1 : (this.#kept[index] ?? 1);
  }

  /** The index of a row number; -1 for a row that is not shown. */
  index(row: number): number {
    if (this.#kept !== null) return this.#places.get(row) ?? -1;
    return row >= 1 && row <= this.#count ? row - 1 : -1;
  }

  stored(row: number): GridRow | undefined {
    return this.#stored.get(row);
  }

  /** The row, empty if the workbook doesn't have it. */
  get(row: number): GridRow {
    return this.#stored.get(row) ?? { _row: row, cells: {} };
  }

  /** The row numbers from one to another, filtered ones too. */
  between(first: number, last: number): number[] {
    const top = Math.min(first, last);
    return Array.from({ length: Math.abs(last - first) + 1 }, (_, index) => top + index);
  }
}
