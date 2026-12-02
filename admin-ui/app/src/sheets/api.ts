/* The one Sheets API surface the shell and the Sheets screen share. The
 * service in backend/src/sheets/server.rs owns workbook creation: POST
 * /workbooks with a name answers 201 with the new workbook's id and name.
 * Sheet, column, style and view mutations are all parameterised writes on
 * the same workbook; none of them names a SQL identifier from user input. */

import type { CellStyle, Chart, ChartInput, Field, GridRow, SheetInfo } from "./types";

const API = "/sheets/api";

export interface Workbook {
  id: string;
  name: string;
}

/** The workbooks on this box, `[]` when the answer is not a list, or null when the service is not there (404). */
export async function listWorkbooks(signal?: AbortSignal): Promise<Workbook[] | null> {
  const response = await fetch(`${API}/workbooks`, { credentials: "same-origin", signal });
  if (response.status === 404) return null;
  if (!response.ok) throw new Error((await response.text()).slice(0, 400));
  const body: unknown = await response.json();
  return Array.isArray(body) ? (body as Workbook[]) : [];
}

/** Makes a workbook named `name` and answers with it. */
export async function createWorkbook(name: string): Promise<Workbook> {
  const response = await fetch(`${API}/workbooks`, {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name }),
  });
  if (!response.ok) throw new Error((await response.text()).slice(0, 400));
  return (await response.json()) as Workbook;
}

export async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${API}${path}`, {
    ...init,
    credentials: "same-origin",
    headers: init?.body ? { "Content-Type": "application/json", ...init.headers } : init?.headers,
  });
  if (!response.ok) throw new Error((await response.text()).slice(0, 400));
  return (await response.json()) as T;
}

export function listSheets(workbook: string): Promise<SheetInfo[]> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets`);
}

export function addSheet(workbook: string, name: string): Promise<SheetInfo> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets`, {
    method: "POST",
    body: JSON.stringify({ name }),
  });
}

export function updateSheet(workbook: string, sheet: string, change: { name?: string; frozenRow?: boolean; frozenColumn?: boolean }): Promise<SheetInfo> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}`, {
    method: "PATCH",
    body: JSON.stringify(change),
  });
}

export function removeSheet(workbook: string, sheet: string): Promise<{ ok: true }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}`, { method: "DELETE" });
}

export function listRows(workbook: string, sheet: string): Promise<GridRow[]> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/rows`);
}

export function addField(workbook: string, sheet: string, name: string, kind: string): Promise<Field> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/fields`, {
    method: "POST",
    body: JSON.stringify({ name, kind }),
  });
}

export function updateField(workbook: string, sheet: string, field: string, name: string): Promise<Field> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/fields/${encodeURIComponent(field)}`, {
    method: "PATCH",
    body: JSON.stringify({ name }),
  });
}

export function removeField(workbook: string, sheet: string, field: string): Promise<{ ok: true }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/fields/${encodeURIComponent(field)}`, {
    method: "DELETE",
  });
}

/** Inserts a blank row above `row`, or deletes `row` and closes the gap. */
export function shiftRow(workbook: string, sheet: string, row: number, direction: "insert" | "delete"): Promise<{ ok: true; row: number }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/rows/shift`, {
    method: "POST",
    body: JSON.stringify({ row, direction }),
  });
}

export function putCell(workbook: string, sheet: string, row: number, field: string, value: unknown): Promise<{ ok: true }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/cells`, {
    method: "PUT",
    body: JSON.stringify({ row, field, value }),
  });
}

/** One bounded batch of style writes. A null style clears the cell's style. */
export function setMerge(workbook: string, sheet: string, row: number, field: string, rowspan: number, colspan: number): Promise<{ ok: true }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/merges/set`, {
    method: "POST",
    body: JSON.stringify({ row, field, rowspan, colspan }),
  });
}

export function clearMerge(workbook: string, sheet: string, row: number, field: string): Promise<{ ok: true }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/merges/clear`, {
    method: "POST",
    body: JSON.stringify({ row, field }),
  });
}

export function putStyles(
  workbook: string,
  sheet: string,
  changes: { row: number; field: string; style: CellStyle | null }[],
): Promise<{ ok: true }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/styles`, {
    method: "PUT",
    body: JSON.stringify({ changes }),
  });
}

/** Charts are first-class workbook objects: the definition lives beside the
 * cells in workbook.db, so a .sheets export carries it in the same file. */
export function listCharts(workbook: string, sheet: string): Promise<Chart[]> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/charts`);
}

export function putChart(workbook: string, sheet: string, chart: ChartInput): Promise<Chart> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/charts`, {
    method: "POST",
    body: JSON.stringify(chart),
  });
}

export function deleteChart(workbook: string, sheet: string, id: string): Promise<{ ok: true }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/sheets/${encodeURIComponent(sheet)}/charts/${encodeURIComponent(id)}`, {
    method: "DELETE",
  });
}

export function runQuery(workbook: string, sql: string): Promise<{ columns: string[]; rows: unknown[][]; truncated: boolean }> {
  return request(`/workbooks/${encodeURIComponent(workbook)}/query`, { method: "POST", body: JSON.stringify({ sql }) });
}
