/* The shapes the Sheets screen and the /sheets/api/ service exchange.
 * Kept apart from the screen so the grid, the clipboard and the style
 * commands all speak about the same cell. A style is a small, bounded set
 * of display options; the value of a cell stays in the typed column. */

/* The chart vocabulary is the MDX chart node's own set of types, all but
 * the ring: a Sheets chart is the same figure, fed by this workbook
 * instead of an external src. */
import { CHART_TYPES as DOCUMENT_CHART_TYPES } from "@/mdx/schema";

export type ChartType = Exclude<(typeof DOCUMENT_CHART_TYPES)[number], "donut">;

export const CHART_TYPES = DOCUMENT_CHART_TYPES.filter((t): t is ChartType => t !== "donut");

export const KINDS = ["text", "number", "boolean", "date", "formula", "mdx", "any"] as const;
export type Kind = (typeof KINDS)[number];

export const NUMBER_FORMATS = ["auto", "number", "percent", "currency", "date"] as const;
export type NumberFormat = (typeof NUMBER_FORMATS)[number];

export const ALIGNMENTS = ["left", "center", "right"] as const;
export type Alignment = (typeof ALIGNMENTS)[number];

/** Named families, never raw CSS: the grid maps each to a literal class. */
export const FONT_FAMILIES = ["sans", "serif", "mono"] as const;
export type FontFamily = (typeof FONT_FAMILIES)[number];

/** A fixed set so every size has a literal class under the app's CSP. */
export const FONT_SIZES = [8, 9, 10, 11, 12, 14, 16, 18, 20, 24] as const;
export type FontSize = (typeof FONT_SIZES)[number];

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
  fontFamily?: FontFamily;
  fontSize?: FontSize;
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
  /** Anchor cells carry a span; covered cells are hidden in the grid. */
  merge?: { rowspan?: number; colspan?: number; hidden?: boolean };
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

/** A chart's window onto the grid: an inclusive row span and the field ids
 * in order. The first field supplies category labels when there are two or
 * more; the rest are numeric series. Field ids survive an export/import, so
 * a chart keeps pointing at the same columns in a restored workbook. */
export interface ChartRange {
  startRow: number;
  endRow: number;
  fields: string[];
}

export interface Chart {
  id: string;
  sheet: string;
  type: ChartType;
  title: string;
  range: ChartRange;
}

/** Sent by the dialog: the service assigns the id if there is none. */
export type ChartInput = Omit<Chart, "id" | "sheet"> & { id?: string };

export interface CellRef {
  row: number;
  fieldId: string;
}

/** A committed change. `undo` and `redo` are idempotent service calls so a
 * history entry can be replayed after a reload or a failed step. */
export interface HistoryEntry {
  label: string;
  undo: () => Promise<unknown>;
  redo: () => Promise<unknown>;
}
