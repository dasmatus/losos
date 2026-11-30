/* The shapes the Sheets screen and the /sheets/api/ service exchange.
 * Kept apart from the screen so the grid, the clipboard and the style
 * commands all speak about the same cell. A style is a small, bounded set
 * of display options; the value of a cell stays in the typed column. */

export const KINDS = ["text", "number", "boolean", "date", "formula", "mdx"] as const;
export type Kind = (typeof KINDS)[number];

export const NUMBER_FORMATS = ["auto", "number", "percent", "currency", "date"] as const;
export type NumberFormat = (typeof NUMBER_FORMATS)[number];

export const ALIGNMENTS = ["left", "center", "right"] as const;
export type Alignment = (typeof ALIGNMENTS)[number];

/** The only style fields the service stores and the grid paints. */
export interface CellStyle {
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
  /** CSS hex colour, e.g. #b42318. Only palette values are sent. */
  color?: string;
  fill?: string;
  align?: Alignment;
  numberFormat?: NumberFormat;
}

export interface Field {
  id: string;
  name: string;
  kind: Kind;
  position: number;
  column: string;
}

export interface SheetInfo {
  id: string;
  name: string;
  fields: Field[];
  /** Whether the first row and/or column stay put while the grid scrolls. */
  frozenRow?: boolean;
  frozenColumn?: boolean;
}

export interface CellData {
  raw: unknown;
  value: unknown;
  error?: string;
  style?: CellStyle;
}

export interface GridRow {
  _row: number;
  cells: Record<string, CellData>;
}

export interface QueryResult {
  columns: string[];
  rows: unknown[][];
  truncated: boolean;
}

export interface CellRef {
  row: number;
  fieldId: string;
}

/** A committed change. `undo` and `redo` are idempotent service calls so a
 * history entry can be replayed after a reload or a failed step. */
export interface HistoryEntry {
  label: string;
  undo: () => Promise<void>;
  redo: () => Promise<void>;
}
