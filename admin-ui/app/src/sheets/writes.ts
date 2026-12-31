/* Many cells sent to the workbook. A write also names the empty columns it
 * goes to, and the service makes them in the same step. */

import { request } from "./api";
import type { Change } from "./cells";
import { type ColumnPlace, columnsFor } from "./columns";
import type { Field } from "./types";

enum Batch {
  /** What the service takes in one request. */
  Cells = 500,
}

interface Written {
  ok: true;
  /** The sheet's columns after the write. */
  fields?: Field[];
}

const at = (workbook: string, sheet: string) => `/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}`;

const put = (path: string, body: unknown) => request<Written>(path, { method: "PUT", body: JSON.stringify(body) });

function batches<T>(list: readonly T[]): T[][] {
  return Array.from({ length: Math.ceil(list.length / Batch.Cells) }, (_, index) => list.slice(index * Batch.Cells, (index + 1) * Batch.Cells));
}

/** Makes the empty columns among `fields`, for a name, a merge or a style in
 *  one. Answers the sheet's columns, or null when all of them are there. */
export async function makeColumns(workbook: string, sheet: string, fields: readonly Field[]): Promise<Field[] | null> {
  const columns: ColumnPlace[] = columnsFor(fields.map((field) => field.id));
  if (columns.length === 0) return null;
  return (await put(`${at(workbook, sheet)}/columns`, { columns })).fields ?? null;
}

async function values(path: string, changes: readonly Change[]): Promise<Field[] | null> {
  let fields: Field[] | null = null;
  for (const batch of batches(changes.filter((change) => change.value !== undefined))) {
    const cells = batch.map(({ row, field, value }) => ({ row, field: field.id, value }));
    fields = (await put(`${path}/cells/many`, { columns: columnsFor(cells.map((cell) => cell.field)), cells })).fields ?? fields;
  }
  return fields;
}

async function styles(workbook: string, sheet: string, changes: readonly Change[]): Promise<Field[] | null> {
  const styled = changes.filter((change) => change.style !== undefined);
  if (styled.length === 0) return null;
  const fields = await makeColumns(workbook, sheet, styled.map((change) => change.field));
  // Somebody else may have made one of them first, under another id.
  const id = (field: Field) => fields?.find((made) => made.position === field.position)?.id ?? field.id;
  for (const batch of batches(styled)) {
    await put(`${at(workbook, sheet)}/styles`, { changes: batch.map(({ row, field, style }) => ({ row, field: id(field), style })) });
  }
  return fields;
}

/** Sends the changes. When they undo others the styles go first, so a column
 *  that only those had made is empty once its last value goes. */
export async function writeChanges(workbook: string, sheet: string, changes: readonly Change[], undoing = false): Promise<Field[] | null> {
  const path = at(workbook, sheet);
  if (undoing) {
    await styles(workbook, sheet, changes);
    return values(path, changes);
  }
  const fields = await values(path, changes);
  return (await styles(workbook, sheet, changes)) ?? fields;
}
