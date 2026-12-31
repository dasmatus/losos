/* The open sheet of a workbook, and every write to its cells.
 *
 * A write shows on the page at once and then goes to the service, one after
 * the other. Whatever the service answers, the sheet is read again after the
 * last of them, and an answer older than a write is never shown over it. A
 * refused write puts the cells back and says why. */

import * as React from "react";
import { listCharts, listRows, listSheets } from "./api";
import { before, type Change, show, withChanges } from "./cells";
import { emptyColumn, isLettered, takenOver } from "./columns";
import type { Chart, Field, GridRow, SheetInfo } from "./types";
import { writeChanges } from "./writes";

export interface Open {
  /** The workbook they are from; while another opens, the last one. */
  book: string | null;
  sheets: SheetInfo[];
  /** The sheet that is shown. */
  sheet: SheetInfo | null;
  rows: GridRow[];
  charts: Chart[];
}

const nothing: Open = { book: null, sheets: [], sheet: null, rows: [], charts: [] };

const emptyRow = (row: number): GridRow => ({ _row: row, cells: {} });

export interface OpenWorkbook extends Open {
  setCharts: (next: (charts: Chart[]) => Chart[]) => void;
  /** Reads the sheet again. */
  reload: () => Promise<void>;
  /** Shows another sheet, or the first one for null. */
  open: (sheet: string | null) => Promise<void>;
  /** What the cells of the changes hold now. */
  before: (changes: readonly Change[]) => Change[];
  /** Writes to the sheet that is shown, or to `to`, for undoing. */
  write: (changes: readonly Change[], undoing?: boolean, to?: string) => Promise<void>;
  /** Shows a formula's result until the service's own is here. */
  preview: (change: Change, value: unknown) => void;
}

/** `onIds` hears of columns that go by another id now, because somebody else
 *  made them first. */
export function useWorkbook(workbook: string | null, onIds: (ids: ReadonlyMap<string, string>) => void): OpenWorkbook {
  const [shown, setShown] = React.useState(nothing);
  /** What is shown, also between two draws. */
  const now = React.useRef(nothing);
  const newest = React.useRef(workbook);
  const wanted = React.useRef<string | null>(null);
  const reads = React.useRef(0);
  const writes = React.useRef(0);
  const waiting = React.useRef(0);
  const last = React.useRef<Promise<unknown>>(Promise.resolve());

  const put = (next: Open) => {
    now.current = next;
    setShown(next);
  };

  const load = async (book: string) => {
    if (book !== newest.current) return;
    const read = ++reads.current;
    const written = writes.current;
    const cells = async (id: string) =>
      // An older box has no chart route; the grid still opens without one.
      Promise.all([listRows(book, id), listCharts(book, id).catch(() => [] as Chart[])]);
    const early = wanted.current;
    const [sheets, ahead] = await Promise.all([listSheets(book), early === null ? null : cells(early).catch(() => null)]);
    const sheet = sheets.find(({ id }) => id === early) ?? sheets[0] ?? null;
    const [rows, charts] = sheet === null ? [[], []] : sheet.id === early && ahead !== null ? ahead : await cells(sheet.id);
    // A later read, or the one after a write, shows what is newer.
    if (read !== reads.current || written !== writes.current || waiting.current > 0) return;
    wanted.current = sheet?.id ?? null;
    if (sheet !== null) onIds(takenOver(sheet.id, sheet.fields));
    put({ book, sheets, sheet, rows, charts });
  };

  React.useEffect(() => {
    newest.current = workbook;
    wanted.current = null;
    reads.current++;
    if (workbook === null) put(nothing);
  }, [workbook]);

  /** The column as the sheet has it now: it may have been made meanwhile. */
  const current = (change: Change): Change => {
    const { sheet } = now.current;
    if (sheet === null) return change;
    const known = (field: Field) => sheet.fields.find(({ id }) => id === field.id) ?? sheet.fields.find(({ position }) => isLettered(field) && position === field.position);
    const field = known(change.field) ?? (isLettered(change.field) ? emptyColumn(sheet.id, change.field.position) : change.field);
    return { ...change, field };
  };

  const change = (changes: readonly Change[]) => put({ ...now.current, rows: withChanges(now.current.rows, changes) });

  const holding = (changes: readonly Change[]) => {
    const rows = new Map(now.current.rows.map((row) => [row._row, row]));
    return before((row) => rows.get(row) ?? emptyRow(row), changes);
  };

  const write = async (given: readonly Change[], undoing = false, to = now.current.sheet?.id) => {
    if (workbook === null || to === undefined || given.length === 0) return;
    const isShown = () => now.current.book === workbook && now.current.sheet?.id === to;
    const changes = isShown() ? given.map(current) : given;
    const old = holding(changes);
    writes.current++;
    waiting.current++;
    if (isShown()) change(changes);
    const sent = last.current.then(() => writeChanges(workbook, to, changes, undoing));
    last.current = sent.catch(() => undefined);
    try {
      await sent;
    } catch (reason) {
      if (isShown()) change(old);
      throw reason;
    } finally {
      waiting.current--;
      if (waiting.current === 0) await load(newest.current ?? workbook).catch(() => undefined);
    }
  };

  const preview = (cell: Change, value: unknown) => {
    const { field, row } = current(cell);
    const { rows } = now.current;
    const held = rows.find(({ _row }) => _row === row)?.cells[field.column];
    if (held === undefined || show(held.raw) !== show(cell.value)) return;
    put({ ...now.current, rows: rows.map((line) => (line._row === row ? { ...line, cells: { ...line.cells, [field.column]: { ...held, value } } } : line)) });
  };

  return {
    ...shown,
    setCharts: (next) => put({ ...now.current, charts: next(now.current.charts) }),
    reload: async () => {
      if (workbook !== null) await load(workbook);
    },
    open: async (sheet) => {
      wanted.current = sheet;
      if (workbook !== null) await load(workbook);
    },
    before: (changes) => holding(changes.map(current)),
    write,
    preview,
  };
}
