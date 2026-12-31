/* The merged cells of a sheet by place. The service keeps a merge with its
 * first cell; the others under it are worked out here, so a merge may reach
 * over rows and columns that are still empty. */

import type { Field, GridRow } from "./types";

export interface Merge {
  row: number;
  column: number;
  rows: number;
  columns: number;
}

export class Merges {
  readonly #all: Merge[] = [];
  readonly #under = new Map<string, Merge>();

  constructor(rows: readonly GridRow[], fields: readonly Field[]) {
    for (const row of rows) {
      for (const field of fields) {
        const span = row.cells[field.column]?.merge;
        if (span?.rowspan === undefined) continue;
        this.#add({ row: row._row, column: field.position, rows: span.rowspan, columns: span.colspan ?? 1 });
      }
    }
  }

  #add(merge: Merge) {
    this.#all.push(merge);
    for (let row = merge.row; row < merge.row + merge.rows; row++) {
      for (let column = merge.column; column < merge.column + merge.columns; column++) this.#under.set(`${row}:${column}`, merge);
    }
  }

  get none(): boolean {
    return this.#all.length === 0;
  }

  /** The merge a cell belongs to. */
  at(row: number, column: number): Merge | undefined {
    return this.none ? undefined : this.#under.get(`${row}:${column}`);
  }

  /** The merges that reach into a window; the ends are not included. */
  within(rows: readonly [number, number], columns: readonly [number, number]): Merge[] {
    return this.#all.filter(
      (merge) => merge.row < rows[1] && merge.row + merge.rows > rows[0] && merge.column < columns[1] && merge.column + merge.columns > columns[0],
    );
  }
}
