/* What a chart draws. Its definition only says which cells to read, so an
 * edited cell moves the figure with the next draw of the grid. */

import { show } from "./cells";
import { columnIndex, isStored } from "./columns";
import type { Chart, ChartRange, Field, GridRow } from "./types";

enum Limit {
  Rows = 500,
  LastRow = 1_000_000,
}

export interface ChartView {
  chart: Chart;
  labels: string[];
  series: { name: string; values: number[] }[];
}

/** An A1-style rectangle as a chart's range of columns the workbook has. */
export function parseRange(text: string, fields: readonly Field[]): ChartRange | null {
  const match = /^([A-Za-z]+)(\d+)\s*:\s*([A-Za-z]+)(\d+)$/.exec(text.trim());
  if (match === null) return null;
  const columns = [columnIndex(match[1]!), columnIndex(match[3]!)];
  const rows = [Number(match[2]), Number(match[4])];
  const startRow = Math.min(...rows);
  const endRow = Math.max(...rows);
  if (startRow < 1 || endRow > Limit.LastRow || endRow - startRow >= Limit.Rows) return null;
  const picked = fields.slice(Math.min(...columns), Math.max(...columns) + 1).filter(isStored);
  return picked.length === 0 ? null : { startRow, endRow, fields: picked.map((field) => field.id) };
}

/** With two columns or more the first one names the points. */
export function chartView(chart: Chart, rows: readonly GridRow[], fields: readonly Field[]): ChartView {
  const picked = chart.range.fields.flatMap((id) => fields.find((field) => field.id === id) ?? []);
  const label = picked.length > 1 ? picked[0] : undefined;
  const read = rows.filter((row) => row._row >= chart.range.startRow && row._row <= chart.range.endRow).sort((a, b) => a._row - b._row);
  const cell = (row: GridRow, field: Field) => row.cells[field.column]?.value ?? row.cells[field.column]?.raw;
  return {
    chart,
    labels: read.map((row) => (label === undefined ? "" : show(cell(row, label))) || String(row._row)),
    series: (label === undefined ? picked : picked.slice(1)).map((field) => ({
      name: field.name,
      values: read.map((row) => {
        const value = cell(row, field);
        const number = typeof value === "number" ? value : Number(value);
        return Number.isFinite(number) ? number : 0;
      }),
    })),
  };
}
