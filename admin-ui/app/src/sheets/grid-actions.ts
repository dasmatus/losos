/* What the grid asks of the page. One object for as long as the page is
 * open, so handing it to every cell draws none of them again. */

import * as React from "react";
import type { CellRef, Field } from "./types";

export interface GridActions {
  /** The mouse went down on a cell. */
  press: (ref: CellRef, shift: boolean) => void;
  /** The mouse came over a cell. */
  enter: (ref: CellRef) => void;
  click: (ref: CellRef, shift: boolean) => void;
  /** A double click, or a click on a cell drawn as plain text. */
  begin: (ref: CellRef) => void;
  /** The cursor is in a cell. */
  open: (ref: CellRef) => void;
  draft: (ref: CellRef, value: string) => void;
  /** The cursor left a cell, with this text in it. */
  leave: (field: Field, row: number, value: string | undefined) => void;
  /** Saves, then goes on by so many rows and columns. */
  next: (field: Field, row: number, value: string, rows: number, columns: number) => void;
  move: (rows: number, columns: number) => void;
  cancel: () => void;
  /** Opens a cell's MDX, writes in it, or closes it with null. */
  mdx: (ref: CellRef, source: string | null) => void;
  /** The mouse went down on the handle that fills. */
  fill: (ref: CellRef) => void;
  rename: (field: Field) => void;
  remove: (field: Field) => void;
  sort: (direction: "asc" | "desc") => void;
  /** The end of the empty rows is near. */
  further: () => void;
}

/** The same object each time, calling the newest functions. */
export function useSteady(actions: GridActions): GridActions {
  const newest = React.useRef(actions);
  React.useLayoutEffect(() => {
    newest.current = actions;
  });
  const [steady] = React.useState(
    () => Object.fromEntries(Object.keys(actions).map((name) => [name, (...args: unknown[]) => (newest.current[name as keyof GridActions] as (...given: unknown[]) => void)(...args)])) as unknown as GridActions,
  );
  return steady;
}
