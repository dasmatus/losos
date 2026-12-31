/* A cell's value: as text, as the service takes it, and written into the
 * rows on the page before the service has answered. */

import { columnLetter } from "./columns";
import type { CellData, CellStyle, Field, GridRow, NumberFormat } from "./types";

/** A write to one cell. What is left out stays as it is. */
export interface Change {
  row: number;
  field: Field;
  value?: unknown;
  style?: CellStyle | null;
}

export function show(value: unknown): string {
  if (value === null || value === undefined) return "";
  if (typeof value === "object") return JSON.stringify(value);
  return String(value);
}

export function displayed(value: unknown, format?: NumberFormat): string {
  if (format === undefined || format === "auto") return show(value);
  const number = typeof value === "number" ? value : Number(value);
  if (value === "" || value === null || value === undefined || !Number.isFinite(number)) return show(value);
  switch (format) {
    case "number":
      return number.toLocaleString("en-US", { maximumFractionDigits: 2 });
    case "percent":
      return `${(number * 100).toFixed(1)}%`;
    case "currency":
      return `${number.toFixed(2)} €`;
    case "date":
      return new Date(number).toLocaleDateString("en-US");
    default:
      return show(value);
  }
}

/** A plain number. `007` and `1e400` are text, as somebody meant them. */
const plainNumber = /^-?(0|[1-9]\d{0,14})(\.\d+)?$/;

/** What was typed, as a column of this kind keeps it; nothing is null. */
export function convert(raw: string, kind: Field["kind"]): unknown {
  if (raw === "") return null;
  if (kind === "any") return plainNumber.test(raw.trim()) ? Number(raw) : raw;
  // What is no number goes as it was typed, and the service says why not.
  if (kind === "number") return raw.trim() === "" ? null : Number.isFinite(Number(raw)) ? Number(raw) : raw;
  if (kind === "formula") return raw.startsWith("=") ? raw : `=${raw}`;
  if (kind === "boolean") return raw === "true";
  return raw;
}

/** Whether a cell is worked out from a formula. */
export function isFormula(field: Field, raw: string): boolean {
  return field.kind === "formula" || (field.kind === "any" && raw.startsWith("="));
}

/** Whether a column can hold numbers to add up or draw. */
export const isNumeric = (field: Field | undefined): boolean =>
  field !== undefined && (field.kind === "number" || field.kind === "formula" || field.kind === "any");

function changed(cell: CellData | undefined, change: Change): CellData {
  const next: CellData = { ...(cell ?? { raw: null, value: null }) };
  if (change.value !== undefined) {
    next.raw = change.value;
    // A formula shows what it showed until its result is here.
    if (!isFormula(change.field, show(change.value))) next.value = change.value;
    delete next.error;
  }
  if (change.style !== undefined) next.style = change.style ?? undefined;
  return next;
}

/** The rows with the changes in them. Rows that are not touched stay the
 *  same objects, so the grid draws only what changed. */
export function withChanges(rows: readonly GridRow[], changes: readonly Change[]): GridRow[] {
  const byRow = new Map<number, Change[]>();
  for (const change of changes) {
    const own = byRow.get(change.row);
    if (own === undefined) byRow.set(change.row, [change]);
    else own.push(change);
  }
  const write = (row: GridRow): GridRow => {
    const own = byRow.get(row._row);
    if (own === undefined) return row;
    byRow.delete(row._row);
    const cells = { ...row.cells };
    for (const change of own) cells[change.field.column] = changed(cells[change.field.column], change);
    return { ...row, cells };
  };
  const out = rows.map(write);
  const added = [...byRow.keys()].map((_row) => write({ _row, cells: {} }));
  return added.length === 0 ? out : [...out, ...added].sort((a, b) => a._row - b._row);
}

/** What the cells of `changes` hold now, for undoing them. */
export function before(rowOf: (row: number) => GridRow, changes: readonly Change[]): Change[] {
  return changes.map((change) => {
    const cell = rowOf(change.row).cells[change.field.column];
    return {
      row: change.row,
      field: change.field,
      ...(change.value !== undefined && { value: cell?.raw ?? null }),
      ...(change.style !== undefined && { style: cell?.style ?? null }),
    };
  });
}

/** The row as formulas read it: a column goes by its name, its letter and
 *  the service's own name for it. */
export function forFormulas(row: GridRow, fields: readonly Field[]): Record<string, unknown> {
  const out: Record<string, unknown> = { _row: row._row };
  for (const field of fields) {
    const raw = row.cells[field.column]?.raw ?? null;
    out[field.column] = raw;
    out[columnLetter(field.position)] = raw;
  }
  for (const field of fields) out[field.name] = row.cells[field.column]?.raw ?? null;
  return out;
}

/** Whether a cell holds anything at all. */
export const isFilled = (cell: CellData | undefined): boolean =>
  cell !== undefined && ((cell.raw !== null && cell.raw !== undefined && cell.raw !== "") || cell.style !== undefined);
