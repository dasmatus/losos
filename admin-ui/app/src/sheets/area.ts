/* The chosen rectangle of a sheet and what can be read out of it. Places are
 * row numbers and column positions, both ends included. */

import { type Change, convert, isFilled, isFormula, isNumeric, show } from "./cells";
import type { CellStyle, Field, GridRow } from "./types";

enum Limit {
  /** What one change may touch. */
  Cells = 50_000,
}

export interface Area {
  top: number;
  bottom: number;
  left: number;
  right: number;
}

export interface Copied {
  text: string;
  styles: (CellStyle | null)[][];
}

export const cellsOf = (area: Area): number => (area.bottom - area.top + 1) * (area.right - area.left + 1);

export const tooMany = (count: number): boolean => count > Limit.Cells;

const steps = (from: number, to: number) => Array.from({ length: Math.max(0, to - from + 1) }, (_, index) => from + index);

/** Every cell of the area, row by row. */
export function* walk(area: Area, fields: readonly Field[]): Generator<{ row: number; field: Field }> {
  for (const row of steps(area.top, area.bottom)) {
    for (const field of fields.slice(area.left, area.right + 1)) yield { row, field };
  }
}

const within = (rows: readonly GridRow[], area: Area) => rows.filter((row) => row._row >= area.top && row._row <= area.bottom);

/** Empties every cell of the area that has something in it. */
export function clearing(area: Area, rows: readonly GridRow[], fields: readonly Field[]): Change[] {
  const columns = fields.slice(area.left, area.right + 1);
  return within(rows, area).flatMap((row) =>
    columns.filter((field) => isFilled(row.cells[field.column])).map((field) => ({ row: row._row, field, value: null, style: null })),
  );
}

export interface Totals {
  count: number;
  sum: number;
  average: number;
}

export function totals(area: Area, rows: readonly GridRow[], fields: readonly Field[]): Totals | null {
  let count = 0;
  let sum = 0;
  const columns = fields.slice(area.left, area.right + 1).filter(isNumeric);
  for (const row of within(rows, area)) {
    for (const field of columns) {
      const value = row.cells[field.column]?.value;
      const number = typeof value === "string" && value.trim() !== "" ? Number(value) : value;
      if (typeof number !== "number" || !Number.isFinite(number)) continue;
      count++;
      sum += number;
    }
  }
  return count === 0 ? null : { count, sum, average: sum / count };
}

export function copied(area: Area, rowOf: (row: number) => GridRow, fields: readonly Field[]): Copied {
  const columns = fields.slice(area.left, area.right + 1);
  const read = steps(area.top, area.bottom).map((row) => columns.map((field) => rowOf(row).cells[field.column]));
  return {
    text: read.map((line) => line.map((cell) => show(cell?.raw ?? cell?.value)).join("\t")).join("\n"),
    styles: read.map((line) => line.map((cell) => cell?.style ?? null)),
  };
}

/** A pasted text as lines of cells; the last line break ends no line. */
export const parseTable = (text: string): string[][] => text.replace(/\r/g, "").replace(/\n$/, "").split("\n").map((line) => line.split("\t"));

/** The table written from one cell on. A blank only empties what is filled,
 *  so it makes no column of its own. */
export function pasting(table: readonly string[][], from: { row: number; column: number }, styles: Copied["styles"] | null, rowOf: (row: number) => GridRow, fields: readonly Field[]): Change[] {
  return table.flatMap((line, down) =>
    line.flatMap((text, right) => {
      const field = fields[from.column + right];
      const row = from.row + down;
      if (field === undefined) return [];
      const style = styles?.[down]?.[right] ?? null;
      const cell = rowOf(row).cells[field.column];
      if (text === "" && style === null && !isFilled(cell)) return [];
      const restyled = style !== null || cell?.style !== undefined;
      return [{ row, field, value: convert(text, field.kind), ...(restyled && { style }) }];
    }),
  );
}

/** The column's values in the area, sorted; blanks go last both ways. */
export function sorting(area: Area, rows: readonly GridRow[], field: Field, direction: "asc" | "desc"): Change[] {
  const last = rows.reduce((max, row) => Math.max(max, row._row), 0);
  const known = new Map(rows.map((row) => [row._row, row.cells[field.column]]));
  const cells = steps(area.top, Math.min(area.bottom, last)).map((row) => ({ value: known.get(row)?.raw ?? null, style: known.get(row)?.style ?? null }));
  const blank = (value: unknown) => show(value).trim() === "";
  const compare = (a: unknown, b: unknown) =>
    typeof a === "number" && typeof b === "number" ? a - b : show(a).localeCompare(show(b), undefined, { numeric: true });
  const sorted = [...cells].sort((a, b) => {
    if (blank(a.value) || blank(b.value)) return Number(blank(a.value)) - Number(blank(b.value));
    return direction === "asc" ? compare(a.value, b.value) : compare(b.value, a.value);
  });
  return sorted.flatMap((cell, index) => {
    const old = cells[index]!;
    if (old.value === cell.value && old.style === cell.style) return [];
    return [{ row: area.top + index, field, value: cell.value, style: cell.style }];
  });
}

export function replacing(rows: readonly GridRow[], fields: readonly Field[], find: string, by: string): Change[] {
  const needle = find.toLowerCase();
  return rows.flatMap((row) =>
    fields.flatMap((field) => {
      const text = show(row.cells[field.column]?.raw);
      if (isFormula(field, text) || !text.toLowerCase().includes(needle) || !text.includes(find)) return [];
      return [{ row: row._row, field, value: convert(text.replaceAll(find, by), field.kind) }];
    }),
  );
}
