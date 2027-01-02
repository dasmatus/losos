/* Rows that need more than the usual height: the ones with MDX or an error in
 * them. A height is measured once the cell is drawn and then kept, also while
 * the cell is out of view, so the rows below stay where they are. */

import type { Rows } from "./rows";

enum Line {
  Height = 35,
}

export class TallRows {
  readonly #cells: ReadonlyMap<string, number>;

  constructor(cells: ReadonlyMap<string, number> = new Map()) {
    this.#cells = cells;
  }

  /** Measures the tall cells in `scope`. Answers this very object when
   *  nothing changed. */
  measured(scope: HTMLElement): TallRows {
    const next = new Map(this.#cells);
    for (const cell of scope.querySelectorAll<HTMLElement>("[data-cell]")) {
      next.delete(cell.dataset["cell"]!);
      next.delete(`${cell.dataset["cell"]}!`);
    }
    for (const cell of scope.querySelectorAll<HTMLElement>("[data-tall]")) {
      const key = cell.dataset["tall"]!;
      // An error stands under the cell's own line. One more for the border.
      next.set(key, Math.ceil(cell.offsetHeight) + 1 + (key.endsWith("!") ? Line.Height : 0));
    }
    const same = next.size === this.#cells.size && [...next].every(([key, height]) => this.#cells.get(key) === height);
    return same ? this : new TallRows(next);
  }

  /** The rows higher than `least`, by their index in the grid. */
  heights(rows: Rows, least: number): Map<number, number> {
    const out = new Map<number, number>();
    for (const [key, height] of this.#cells) {
      const index = rows.index(Number(key.slice(0, key.indexOf(":"))));
      if (index >= 0 && height > least) out.set(index, Math.max(height, out.get(index) ?? 0));
    }
    return out;
  }
}
