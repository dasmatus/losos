/* LosOS Sheets: the client-rendered grid of one workbook.
 *
 * Every byte on this page comes from /sheets/api/, which nginx proxies to
 * the hardened losos-sheets service on a Unix socket. The grid is React
 * state; nothing is server-rendered. The two Rust pieces imported below run
 * in WebAssembly here: the formula engine from losos-project/common's
 * sheets-core and the MDX renderer from its mdx crate, whose sanitizer is the only thing that
 * ever turns a cell's MDX source into HTML.
 *
 * The page is a spreadsheet workspace in the look of LosOS Office: one ribbon
 * of tabs and ghost icon buttons sits over one framed document with the name
 * box, formula bar, grid and sheet tabs. Every command the old menu bar held
 * lives in a ribbon panel now. Under CSP there is no
 * style="" attribute: formatting is a fixed palette of classes generated
 * from the literal strings below, and its source lives in the workbook's
 * cell_styles table, so it travels with a .sheets file.
 */

import * as React from "react";
import { useSearchParams } from "react-router-dom";
import { KeylineIcon, type IconComponent } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { Badge, BadgeRemove } from "@/components/ui/badge";
import { Input } from "@/components/ui/input";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { HANDBOOK_BASE } from "@/lib/handbook";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { PaneHeader } from "@/screens/settings/rows";
import { CHART_TYPE_KEYS, SheetChart } from "@/sheets/chart";
import { FormulaBar, useSheetHelp } from "@/sheets/formula-line";
import {
  addField,
  addSheet,
  clearMerge,
  createWorkbook,
  deleteChart,
  listWorkbooks,
  putChart,
  removeField,
  removeSheet,
  setMerge,
  shiftRow,
  updateField,
  updateSheet,
  type Workbook,
} from "@/sheets/api";
import { type Area, cellsOf, clearing, type Copied, copied, parseTable, pasting, replacing, sorting, tooMany, totals, walk } from "@/sheets/area";
import { type Change, convert, forFormulas, isFormula, isNumeric, show } from "@/sheets/cells";
import { chartView, parseRange } from "@/sheets/chart-values";
import { address, columnLetter, isStored, wholeSheet } from "@/sheets/columns";
import { Grid, type GridHandle } from "@/sheets/grid";
import { useSteady } from "@/sheets/grid-actions";
import { fontFamilyKeys, numberFormatKeys, palette } from "@/sheets/looks";
import { Merges } from "@/sheets/merges";
import { heightOf, reachable, Rows } from "@/sheets/rows";
import { useWorkbook } from "@/sheets/use-workbook";
import { makeColumns } from "@/sheets/writes";
import type {
  Alignment,
  CellRef,
  CellStyle,
  Chart,
  ChartType,
  Field,
  FontFamily,
  FontSize,
  HistoryEntry,
  NumberFormat,
} from "@/sheets/types";
import { CHART_TYPES, FONT_FAMILIES, FONT_SIZES, KINDS, NUMBER_FORMATS } from "@/sheets/types";
import { formulaValue } from "@/sheets/wasm";
import { ArrowDown, ArrowUpDown, Bold, ChartColumn, CircleQuestion, Clipboard, Code, Copy, Download, FileArrowDown, FilePlus, FileSpreadsheet, FileText, Filter, Italic, MoreVertical, Plus, Redo, Scissors, Search, Table, TextAlignCenter, TextAlignEnd, TextAlignStart, Underline, Undo, Upload, X } from "@keyline-icons/react";

const API = "/sheets/api";
const HISTORY_LIMIT = 60;

/* One strip for the whole workspace: the old File/Edit/Data/Help menus are
 * panels here, and Insert/Format/View keep the tabs the ribbon already had.
 * Home stays the quick-access panel for the commands people reach for most. */
type RibbonTabId = "file" | "home" | "edit" | "insert" | "format" | "data" | "view" | "help";
const RIBBON_TABS: ReadonlyArray<readonly [RibbonTabId, MessageKey]> = [
  ["file", "sheets.ribbon.file"],
  ["home", "sheets.ribbon.home"],
  ["edit", "sheets.ribbon.edit"],
  ["insert", "sheets.ribbon.insert"],
  ["format", "sheets.ribbon.format"],
  ["data", "sheets.ribbon.data"],
  ["view", "sheets.ribbon.view"],
  ["help", "sheets.ribbon.help"],
];

const noRows: number[] = [];

export default function Sheets() {
  const t = useT();
  const titleId = React.useId();
  const [search] = useSearchParams();
  const [workbooks, setWorkbooks] = React.useState<Workbook[] | null>(null);
  // The files bar's New workbook lands here with the id the API just made.
  const [selected, setSelected] = React.useState<string | null>(search.get("workbook"));
  const [cell, setCell] = React.useState<CellRef | null>(null);
  const [anchor, setAnchor] = React.useState<CellRef | null>(null);
  const [editing, setEditing] = React.useState(false);
  const [editingMdx, setEditingMdx] = React.useState<{ row: number; field: string; source: string } | null>(null);
  const [drafts, setDrafts] = React.useState<Record<string, string>>({});
  /** The cell whose formula was begun in the bar. */
  const [begun, setBegun] = React.useState("");
  const giving = React.useRef(false);
  // Empty rows and columns shown beyond the usual ones; none of them exist.
  const [deep, setDeep] = React.useState(0);
  const [wide, setWide] = React.useState(0);
  const [history, setHistory] = React.useState<HistoryEntry[]>([]);
  const [future, setFuture] = React.useState<HistoryEntry[]>([]);
  const [nameDraft, setNameDraft] = React.useState<string | null>(null);
  const [filter, setFilter] = React.useState("");
  const [findOpen, setFindOpen] = React.useState(false);
  const [findText, setFindText] = React.useState("");
  const [replaceText, setReplaceText] = React.useState("");
  const [findIndex, setFindIndex] = React.useState(0);
  const [rename, setRename] = React.useState<{ kind: "sheet" | "field"; id: string; value: string } | null>(null);
  const [confirm, setConfirm] = React.useState<{ kind: "sheet" | "field" | "rows" | "unmerge"; id: string; name: string } | null>(null);
  const [newBook, setNewBook] = React.useState(false);
  const [newName, setNewName] = React.useState("");
  const [newField, setNewField] = React.useState("");
  const [fieldKind, setFieldKind] = React.useState<(typeof KINDS)[number]>("text");
  const [message, setMessage] = React.useState("");
  const [error, setError] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [ribbonTab, setRibbonTab] = React.useState<RibbonTabId>("home");
  const [chartOpen, setChartOpen] = React.useState(false);
  const [chartType, setChartType] = React.useState<ChartType>("bar");
  const [chartRange, setChartRange] = React.useState("");
  const [chartTitle, setChartTitle] = React.useState("");
  const excelInput = React.useRef<HTMLInputElement>(null);
  const sheetsInput = React.useRef<HTMLInputElement>(null);
  const columnInput = React.useRef<HTMLInputElement>(null);
  const exportLink = React.useRef<HTMLAnchorElement>(null);
  const csvLink = React.useRef<HTMLAnchorElement>(null);
  const xlsxLink = React.useRef<HTMLAnchorElement>(null);
  const odsLink = React.useRef<HTMLAnchorElement>(null);
  const grid = React.useRef<GridHandle>(null);
  /** The cell that gets the keyboard once it is drawn. */
  const focusing = React.useRef<{ ref: CellRef; edit: boolean } | null>(null);
  const dragging = React.useRef(false);
  const shiftClick = React.useRef(false);
  const committing = React.useRef(new Set<string>());
  const clipboard = React.useRef<Copied | null>(null);
  // The cell a drag of the fill handle began in.
  const filling = React.useRef<CellRef | null>(null);

  // Columns somebody else made first go by another id from here on.
  const book = useWorkbook(selected, (ids) => {
    if (ids.size === 0) return;
    const moved = (ref: CellRef | null) => (ref !== null && ids.has(ref.fieldId) ? { ...ref, fieldId: ids.get(ref.fieldId)! } : ref);
    setCell(moved);
    setAnchor(moved);
    setDrafts((current) => Object.fromEntries(Object.entries(current).map(([key, text]) => {
      const [row, id] = key.split(":");
      return [`${row}:${ids.get(id!) ?? id}`, text];
    })));
  });
  const { sheets, sheet, rows, charts, reload } = book;
  const activeSheet = sheet?.id ?? null;
  const workbook = workbooks?.find((b) => b.id === selected) ?? null;

  // What the grid shows: every column to Z and rows to scroll through. Only
  // the ones that were written to are in the workbook.
  const fields = React.useMemo(() => (sheet === null ? [] : wholeSheet(sheet.id, sheet.fields, wide)), [sheet, wide]);
  const lastRow = React.useMemo(() => rows.reduce((max, row) => Math.max(max, row._row), 0), [rows]);
  const wanted = filter.trim().toLowerCase();
  const view = React.useMemo(() => {
    const kept = wanted === "" ? null : rows
      .filter((row) => fields.some((f) => show(row.cells[f.column]?.raw ?? row.cells[f.column]?.value).toLowerCase().includes(wanted)))
      .map((row) => row._row)
      .sort((a, b) => a - b);
    return new Rows(rows, sheet === null ? 0 : heightOf(lastRow, deep), sheet === null ? noRows : kept);
  }, [rows, fields, lastRow, deep, wanted, sheet]);
  const merges = React.useMemo(() => new Merges(rows, fields), [rows, fields]);

  const place = (ref: CellRef | null) => fields.findIndex((f) => f.id === ref?.fieldId);
  const chosen = cell !== null && place(cell) >= 0 ? cell : null;
  const active = chosen ?? (view.count > 0 && fields[0] !== undefined ? { row: view.number(0), fieldId: fields[0].id } : null);
  const activeField = fields[place(active)] ?? null;
  const help = useSheetHelp(React.useMemo(() => fields.slice(0, 1 + Math.max(-1, ...(sheet?.fields ?? []).map((f) => f.position))), [fields, sheet]), lastRow);
  const activeKey = active === null ? "" : `${active.row}:${active.fieldId}`;
  const activeCellData = activeField !== null && active !== null ? view.get(active.row).cells[activeField.column] : undefined;
  const activeRaw = show(activeCellData?.raw ?? "");
  const activeStyle = activeCellData?.style ?? {};
  const formulaText = drafts[activeKey] ?? activeRaw;
  const nameBox = active !== null && activeField !== null ? `${columnLetter(activeField.position)}${active.row}` : "";

  // The rectangular selection. A single cell is a range of one.
  const corner = anchor !== null && place(anchor) >= 0 ? anchor : active;
  const area: Area | null = active === null || corner === null ? null : {
    top: Math.min(corner.row, active.row),
    bottom: Math.max(corner.row, active.row),
    left: Math.min(place(corner), place(active)),
    right: Math.max(place(corner), place(active)),
  };
  const aggregate = area === null ? null : totals(area, rows, fields);

  // The dialog opens with the grid's current rectangle in A1 notation.
  const selectionLabel = area === null ? "" : `${columnLetter(area.left)}${area.top}:${columnLetter(area.right)}${area.bottom}`;

  const chartViews = React.useMemo(() => charts.map((chart) => chartView(chart, rows, fields)), [charts, rows, fields]);

  const matches = React.useMemo(() => {
    const needle = findText.trim().toLowerCase();
    if (needle === "") return [] as CellRef[];
    return rows.flatMap((row) =>
      fields
        .filter((field) => show(row.cells[field.column]?.raw ?? row.cells[field.column]?.value).toLowerCase().includes(needle))
        .map((field) => ({ row: row._row, fieldId: field.id })),
    );
  }, [rows, fields, findText]);

  const refreshWorkbooks = React.useCallback(async () => {
    const list = await listWorkbooks();
    setWorkbooks(list);
    return list ?? [];
  }, []);

  React.useEffect(() => {
    let live = true;
    void refreshWorkbooks()
      .then((list) => {
        if (!live) return;
        // Keep the workbook named in the URL; a stale id falls back to the first.
        if (selected !== null && list.some((b) => b.id === selected)) return;
        setSelected(list[0]?.id ?? null);
      })
      .catch((e: unknown) => {
        if (live) setError(String(e));
      });
    return () => {
      live = false;
    };
  }, [refreshWorkbooks, selected]);

  const newestReload = React.useRef(reload);
  React.useLayoutEffect(() => {
    newestReload.current = reload;
  });
  React.useEffect(() => {
    void newestReload.current().catch((e: unknown) => setError(String(e)));
  }, [selected]);

  // Another sheet starts at its own beginning. The same one, read again
  // after a save, keeps everything: somebody may be typing in it.
  const shownSheet = `${selected ?? ""}/${activeSheet ?? ""}`;
  const [opened, setOpened] = React.useState(shownSheet);
  if (opened !== shownSheet) {
    setOpened(shownSheet);
    setDrafts({});
    setCell(null);
    setAnchor(null);
    setEditing(false);
    setDeep(0);
    setWide(0);
  }

  const act = async (work: () => Promise<void>) => {
    setBusy(true);
    setError("");
    setMessage("");
    try {
      await work();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  const push = (label: string, undo: () => Promise<unknown>, redo: () => Promise<unknown>) => {
    setHistory((current) => [...current, { label, undo, redo }].slice(-HISTORY_LIMIT));
    setFuture([]);
  };

  const undo = () => {
    const entry = history[history.length - 1];
    if (entry === undefined || busy) return;
    void act(async () => {
      await entry.undo();
      setHistory((current) => current.slice(0, -1));
      setFuture((current) => [...current, entry]);
      setMessage(t("sheets.undo"));
    });
  };

  const redo = () => {
    const entry = future[future.length - 1];
    if (entry === undefined || busy) return;
    void act(async () => {
      await entry.redo();
      setFuture((current) => current.slice(0, -1));
      setHistory((current) => [...current, entry]);
      setMessage(t("sheets.redo"));
    });
  };

  /** Every write to cells: on the page at once, then in the workbook, and
   *  undone as one step. */
  const apply = async (label: string, changes: Change[]) => {
    if (changes.length === 0 || activeSheet === null) return;
    if (tooMany(changes.length)) throw new Error(t("sheets.tooFar"));
    const old = book.before(changes);
    await book.write(changes);
    push(label, () => book.write(old, true, activeSheet), () => book.write(changes, false, activeSheet));
  };

  /** Runs `change`, which is no write to cells, and reads the sheet again. */
  const alter = async (change: () => Promise<unknown>) => {
    await change();
    await reload();
  };

  /** The ids of columns, which are made first if they are still empty. */
  const madeIds = async (columns: Field[]): Promise<string[]> => {
    const made = await makeColumns(selected!, activeSheet!, columns.filter((f) => !isStored(f)));
    return columns.map((f) => made?.find((m) => m.position === f.position)?.id ?? f.id);
  };

  const dropDraft = (key: string) => setDrafts(({ [key]: _, ...kept }) => kept);

  const commitValue = (field: Field, row: number, raw: string) => {
    const key = `${row}:${field.id}`;
    committing.current.add(key);
    dropDraft(key);
    setBegun("");
    const source = editingMdx?.field === field.id && editingMdx.row === row ? editingMdx.source : raw;
    return act(async () => {
      const change = { row, field, value: convert(source, field.kind) };
      const text = show(change.value);
      // Worked out beside the save, which does not wait for it.
      const result = isFormula(field, text)
        ? formulaValue(text, forFormulas(view.get(row), fields), rows.map((r) => forFormulas(r, fields))).then(
            (value) => {
              book.preview(change, value);
              return show(value);
            },
            () => "",
          )
        : "";
      try {
        await apply(t("sheets.saved"), [change]);
      } catch (reason) {
        // What was typed is still there to be put right.
        if (field.kind !== "mdx") setDrafts((current) => ({ [key]: source, ...current }));
        throw reason;
      }
      setEditingMdx(null);
      const preview = await result;
      setMessage(preview === "" ? t("sheets.saved") : `${t("sheets.saved")} · ${preview}`);
    }).finally(() => committing.current.delete(key));
  };

  const upload = (kind: "excel" | "sheets", file: File | undefined) => {
    if (!file) return;
    void act(async () => {
      const bytes = await file.arrayBuffer();
      const path = kind === "excel" ? `/import/excel?name=${encodeURIComponent(file.name.replace(/\.[^.]+$/, ""))}` : "/import/sheets";
      const response = await fetch(`${API}${path}`, {
        method: "POST",
        credentials: "same-origin",
        headers: { "Content-Type": "application/octet-stream" },
        body: bytes,
      });
      if (!response.ok) throw new Error((await response.text()).slice(0, 400));
      const imported = (await response.json()) as { workbook: Workbook; notes?: { message: string }[] };
      await refreshWorkbooks();
      setSelected(imported.workbook.id);
      setMessage(imported.notes?.length ? `${t("sheets.notes")}: ${imported.notes.map((n) => n.message).join("; ")}` : t("sheets.saved"));
    });
  };

  const createNewWorkbook = (name: string) =>
    act(async () => {
      const made = await createWorkbook(name);
      setNewName("");
      await refreshWorkbooks();
      setSelected(made.id);
    });

  const select = (ref: CellRef, extend = false) => {
    if (extend) setAnchor((current) => current ?? chosen ?? ref);
    else setAnchor(ref);
    setCell(ref);
  };

  // In the same step as the draw, so the next key finds its cell.
  React.useLayoutEffect(() => {
    const next = focusing.current;
    focusing.current = null;
    if (next !== null) grid.current?.focus(next.ref, next.edit);
  });
  const focusRef = (ref: CellRef, edit = false) => {
    focusing.current = { ref, edit };
  };

  const showColumns = (count: number) => {
    if (count > fields.length && sheet !== null) setWide(count);
    return sheet === null ? fields : wholeSheet(sheet.id, sheet.fields, Math.max(wide, count));
  };

  const move = (dr: number, dc: number, extend = false) => {
    if (active === null) return;
    let index = view.index(active.row) + dr;
    let column = place(active) + dc;
    const under = view.filtered ? undefined : merges.at(view.number(Math.max(index, 0)), column);
    if (under !== undefined) {
      // Into a merged cell as a whole, and out of it past all of it.
      const leaving = under.row === active.row && under.column === place(active);
      index = leaving && dr > 0 ? under.row - 1 + under.rows : under.row - 1;
      column = leaving && dc > 0 ? under.column + under.columns : under.column;
    }
    if (index >= view.count && !view.filtered) setDeep(index + 1);
    const row = view.filtered ? view.number(Math.min(Math.max(index, 0), view.count - 1)) : Math.max(index, 0) + 1;
    const columns = showColumns(column + 1);
    const next = { row, fieldId: columns[Math.min(Math.max(column, 0), columns.length - 1)]!.id };
    select(next, extend);
    setEditing(false);
    focusRef(next);
  };

  /** Goes to an address, also of a cell nobody has written to. */
  const goTo = (text: string) => {
    const at = address(text);
    if (at === null || view.filtered || !reachable(at.row, lastRow)) return;
    const field = showColumns(at.column + 1)[at.column];
    if (field === undefined) return;
    if (at.row > view.count) setDeep(at.row);
    const ref = { row: at.row, fieldId: field.id };
    select(ref);
    focusRef(ref);
  };

  const beginEdit = (ref: CellRef, initial?: string) => {
    const field = fields[place(ref)];
    if (field === undefined) return;
    select(ref);
    if (field.kind === "mdx") {
      setEditingMdx({ row: ref.row, field: field.id, source: show(view.get(ref.row).cells[field.column]?.raw) });
      return;
    }
    if (initial !== undefined) setDrafts((current) => ({ ...current, [`${ref.row}:${field.id}`]: initial }));
    setEditing(true);
    focusRef(ref, true);
  };

  // The formula bar writes to the active cell.
  const draftActive = (value: string) => {
    setDrafts((current) => ({ ...current, [activeKey]: value }));
    if (activeField?.kind === "any" && value.startsWith("=")) {
      giving.current = begun !== activeKey;
      setBegun(activeKey);
    }
    if (activeField?.kind === "mdx" && editingMdx?.field === activeField.id && editingMdx.row === active?.row) setEditingMdx({ ...editingMdx, source: value });
  };
  const saveActive = (draft = drafts[activeKey]) => {
    if (activeField === null || active === null || draft === undefined || committing.current.has(activeKey)) return;
    if (draft === activeRaw) dropActive();
    else void commitValue(activeField, active.row, draft);
  };
  const dropActive = () => {
    dropDraft(activeKey);
    setBegun("");
  };

  const cancelEdit = () => {
    dropActive();
    setEditingMdx(null);
    setEditing(false);
    if (active !== null) focusRef(active);
  };

  const onGridKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    // A button in the grid and the menu it opens have their own keys.
    const on = event.target as Element;
    if (editing || editingMdx !== null || on.closest("button") !== null || !event.currentTarget.contains(on)) return;
    const key = event.key;
    if (key === "ArrowUp" || key === "ArrowDown" || key === "ArrowLeft" || key === "ArrowRight") {
      event.preventDefault();
      move(key === "ArrowUp" ? -1 : key === "ArrowDown" ? 1 : 0, key === "ArrowLeft" ? -1 : key === "ArrowRight" ? 1 : 0, event.shiftKey);
    } else if (key === "Enter" || key === "F2") {
      event.preventDefault();
      if (active !== null) beginEdit(active);
    } else if (key === "Tab") {
      event.preventDefault();
      move(0, event.shiftKey ? -1 : 1);
    } else if (key === "Escape") {
      event.preventDefault();
      setCell(null);
      setAnchor(null);
      setFilter("");
    } else if (key === "Delete" || key === "Backspace") {
      event.preventDefault();
      clearSelection();
    } else if (key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
      event.preventDefault();
      if (active !== null) beginEdit(active, key);
    }
  };

  const clearSelection = () => {
    if (area !== null) void act(() => apply(t("sheets.delete"), clearing(area, rows, fields)));
  };

  /** Keeps the selection with its looks and answers its text. */
  const copySelection = (): string => {
    if (area === null || tooMany(cellsOf(area))) return "";
    clipboard.current = copied(area, (row) => view.get(row), fields);
    return clipboard.current.text;
  };

  const pasteText = (text: string) => {
    if (active === null || text === "") return;
    const table = parseTable(text);
    const from = { row: active.row, column: place(active) };
    const across = from.column + table.reduce((most, line) => Math.max(most, line.length), 0);
    const columns = showColumns(across);
    void act(async () => {
      if (across > columns.length) throw new Error(t("sheets.tooFar"));
      // The looks come along only with the very text that was copied here.
      const styles = clipboard.current?.text.replace(/\n$/, "") === text.replace(/\r/g, "").replace(/\n$/, "") ? clipboard.current.styles : null;
      await apply(t("sheets.paste"), pasting(table, from, styles, (row) => view.get(row), columns));
    });
  };

  const applyStyle = (patch: CellStyle) => {
    if (area === null) return;
    void act(async () => {
      if (tooMany(cellsOf(area))) throw new Error(t("sheets.tooFar"));
      const style = ({ row, field }: { row: number; field: Field }) => ({ ...view.get(row).cells[field.column]?.style, ...patch });
      await apply(t("sheets.ribbon.format"), [...walk(area, fields)].map((at) => ({ ...at, style: style(at) })));
    });
  };

  /* Row insert/delete is a service write: generated table identifiers, one
   * bound row number, and styles/MDX coordinates move with the row. Undo is
   * offered for insert only, where it cannot destroy data. */
  const shiftRowNow = (row: number, direction: "insert" | "delete") => {
    if (selected === null || activeSheet === null) return;
    const shift = (way: "insert" | "delete") => alter(() => shiftRow(selected, activeSheet, row, way));
    void act(async () => {
      await shift(direction);
      if (direction === "insert") push(t("sheets.insertRowAbove"), () => shift("delete"), () => shift("insert"));
      setCell(null);
      setAnchor(null);
    });
  };

  const mergeSelection = () => {
    if (selected === null || activeSheet === null) return;
    if (area === null || cellsOf(area) < 2 || active?.row !== area.top || place(active) !== area.left) {
      setError(t("sheets.mergeAnchor"));
      return;
    }
    const merge = () => alter(async () => {
      const [first] = await madeIds(fields.slice(area.left, area.left + 1));
      await setMerge(selected, activeSheet, area.top, first!, area.bottom - area.top + 1, area.right - area.left + 1);
    });
    const field = active.fieldId;
    void act(async () => {
      await merge();
      push(t("sheets.mergeCells"), () => alter(() => clearMerge(selected, activeSheet, area.top, field)), merge);
    });
  };

  const openChartDialog = () => {
    if (sheet === null) return;
    setChartType("bar");
    setChartTitle("");
    setChartRange(selectionLabel);
    setChartOpen(true);
  };

  const insertChartNow = () => {
    if (selected === null || activeSheet === null) return;
    const range = parseRange(chartRange, fields);
    if (range === null) {
      setError(t("sheets.chartBadRange"));
      return;
    }
    if (!range.fields.some((id) => isNumeric(fields.find((f) => f.id === id)))) {
      setError(t("sheets.chartNoNumeric"));
      return;
    }
    const name = activeSheet;
    void act(async () => {
      const created = await putChart(selected, name, { type: chartType, title: chartTitle, range });
      book.setCharts((current) => [...current, created]);
      push(t("sheets.chartInsert"), () => dropChart(name, created), () => keepChart(name, created));
      setChartOpen(false);
      setMessage(t("sheets.chartCreated"));
    });
  };

  const dropChart = async (name: string, chart: Chart) => {
    await deleteChart(selected!, name, chart.id);
    book.setCharts((current) => current.filter((item) => item.id !== chart.id));
  };
  const keepChart = async (name: string, chart: Chart) => {
    await putChart(selected!, name, chart);
    book.setCharts((current) => [...current.filter((item) => item.id !== chart.id), chart]);
  };

  const removeChartNow = (chart: Chart) => {
    if (selected === null || activeSheet === null) return;
    const name = activeSheet;
    void act(async () => {
      await dropChart(name, chart);
      push(t("sheets.chartRemoved"), () => keepChart(name, chart), () => dropChart(name, chart));
      setMessage(t("sheets.chartRemoved"));
    });
  };

  /* The fill handle copies the active cell's value and style over the
   * rectangle dragged to, written once when the mouse is let go. */
  const flushFill = () => {
    const source = filling.current;
    filling.current = null;
    const field = fields[place(source)];
    if (source === null || field === undefined || area === null) return;
    const from = view.get(source.row).cells[field.column];
    void act(async () => {
      if (tooMany(cellsOf(area))) throw new Error(t("sheets.tooFar"));
      const targets = [...walk(area, fields)].filter((at) => at.row !== source.row || at.field.id !== field.id);
      await apply(t("sheets.fillHint"), targets.map((at) => ({
        ...at,
        value: at.field.kind === field.kind ? (from?.raw ?? null) : convert(show(from?.raw), at.field.kind),
        ...((from?.style ?? view.get(at.row).cells[at.field.column]?.style) !== undefined && { style: from?.style ?? null }),
      })));
    });
  };
  const flushFillRef = React.useRef<() => void>(() => undefined);
  React.useLayoutEffect(() => {
    flushFillRef.current = flushFill;
  });

  const sortActive = (direction: "asc" | "desc") => {
    if (activeField === null || area === null || activeField.kind === "formula" || activeField.kind === "mdx") return;
    void act(() => apply(t(direction === "asc" ? "sheets.sortAsc" : "sheets.sortDesc"), sorting(area, rows, activeField, direction)));
  };

  const replaceAll = () => {
    if (findText.trim() === "") return;
    void act(async () => {
      await apply(t("sheets.replaceAll"), replacing(rows, fields, findText.trim(), replaceText));
      setFindOpen(false);
    });
  };

  const addSheetNow = () => {
    if (selected === null) return;
    const name = `Sheet ${sheets.length + 1}`;
    void act(async () => {
      const created = await addSheet(selected, name);
      await book.open(created.id);
      push(t("sheets.addSheet"), () => alter(() => removeSheet(selected, created.id)), () => alter(() => addSheet(selected, name)));
    });
  };

  const addColumnNow = () => {
    columnInput.current?.focus();
  };

  const createColumn = () => {
    if (sheet === null || selected === null || newField.trim() === "") return;
    const name = newField;
    const kind = fieldKind;
    void act(async () => {
      const created = await addField(selected, sheet.id, name, kind);
      setNewField("");
      await reload();
      push(t("sheets.addField"), () => alter(() => removeField(selected, sheet.id, created.id)), () => alter(() => addField(selected, sheet.id, name, kind)));
    });
  };

  const doRename = () => {
    if (rename === null || selected === null || activeSheet === null || rename.value.trim() === "") return;
    const { kind, id, value } = rename;
    const field = fields.find((f) => f.id === id);
    const previous = kind === "sheet" ? (sheets.find((s) => s.id === id)?.name ?? "") : (field?.name ?? "");
    const call = (name: string) => alter(async () => {
      if (kind === "sheet") return updateSheet(selected, id, { name });
      const [made] = field === undefined ? [id] : await madeIds([field]);
      return updateField(selected, activeSheet, made!, name);
    });
    void act(async () => {
      await call(value);
      setRename(null);
      push(kind === "sheet" ? t("sheets.renameSheet") : t("sheets.renameColumn"), () => call(previous), () => call(value));
    });
  };

  const doDelete = () => {
    if (confirm === null || selected === null || activeSheet === null) return;
    const { kind, id } = confirm;
    if (kind === "rows") {
      setConfirm(null);
      shiftRowNow(Number(id), "delete");
      return;
    }
    void act(async () => {
      if (kind === "sheet") {
        await alter(() => removeSheet(selected, id));
      } else if (kind === "unmerge" && active !== null) {
        const { rowspan = 1, colspan = 1 } = activeCellData?.merge ?? {};
        const { row, fieldId } = active;
        const clear = () => alter(() => clearMerge(selected, activeSheet, row, fieldId));
        await clear();
        push(t("sheets.unmergeCells"), () => alter(() => setMerge(selected, activeSheet, row, fieldId, rowspan, colspan)), clear);
      } else {
        await alter(() => removeField(selected, activeSheet, id));
        setCell(null);
        setAnchor(null);
      }
      setConfirm(null);
    });
  };

  const toggleFreeze = (axis: "row" | "column") => {
    if (sheet === null || selected === null) return;
    void act(() => alter(() => updateSheet(selected, sheet.id, axis === "row" ? { frozenRow: sheet.frozenRow !== true } : { frozenColumn: sheet.frozenColumn !== true })));
  };

  const actions = useSteady({
    press: (ref, shift) => {
      shiftClick.current = shift;
      if (!shift) dragging.current = true;
      select(ref, shift);
    },
    enter: (ref) => {
      if (dragging.current || filling.current !== null) setCell(ref);
    },
    click: (ref, shift) => {
      select(ref, shift || shiftClick.current);
      shiftClick.current = false;
    },
    begin: (ref) => beginEdit(ref),
    open: (ref) => {
      select(ref, shiftClick.current);
      setEditing(true);
    },
    draft: (ref, value) => setDrafts((current) => ({ ...current, [`${ref.row}:${ref.fieldId}`]: value })),
    leave: (field, row, value) => {
      setEditing(false);
      saveCell(field, row, value);
    },
    next: (field, row, value, down, right) => {
      saveCell(field, row, value);
      move(down, right);
    },
    move,
    cancel: cancelEdit,
    mdx: (ref, source) => setEditingMdx(source === null ? null : { row: ref.row, field: ref.fieldId, source }),
    fill: (ref) => {
      filling.current = ref;
      select(ref);
    },
    rename: (field) => setRename({ kind: "field", id: field.id, value: field.name }),
    remove: (field) => setConfirm({ kind: "field", id: field.id, name: field.name }),
    sort: sortActive,
    further: () => setDeep(view.count + 200),
  });

  const saveCell = (field: Field, row: number, value: string | undefined) => {
    const key = `${row}:${field.id}`;
    if (value === undefined || committing.current.has(key)) return;
    if (value === show(view.get(row).cells[field.column]?.raw)) dropDraft(key);
    else void commitValue(field, row, value);
  };

  React.useEffect(() => {
    const onMouseUp = () => {
      dragging.current = false;
      flushFillRef.current();
    };
    window.addEventListener("mouseup", onMouseUp);
    return () => window.removeEventListener("mouseup", onMouseUp);
  }, []);

  React.useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const typing = target !== null && (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable);
      if (!event.ctrlKey && !event.metaKey) return;
      const key = event.key.toLowerCase();
      if (key === "f") {
        event.preventDefault();
        setFindOpen(true);
      } else if (!typing && (key === "z" || key === "y")) {
        event.preventDefault();
        if (key === "y" || event.shiftKey) redo();
        else undo();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const icon = (
    key: string,
    label: string,
    image: IconComponent,
    onClick: () => void,
    disabled = busy,
    pressed?: boolean,
    keys?: string,
  ) => (
    <Tooltip key={key}>
      <TooltipTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            aria-pressed={pressed}
            aria-keyshortcuts={keys}
            data-action={key}
            className={cn("size-7", pressed === true && "bg-accent-wash text-accent hover:bg-accent-wash")}
            disabled={disabled}
            onMouseDown={(e) => e.preventDefault()}
            onClick={onClick}
          />
        }
      >
        <KeylineIcon icon={image} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </TooltipTrigger>
      <TooltipContent side="bottom">
        {label}
        {keys !== undefined && <span className="ml-2">{keys.replaceAll("+", " + ")}</span>}
      </TooltipContent>
    </Tooltip>
  );

  const rule = <span aria-hidden="true" className="mx-1.5 h-5 w-px shrink-0 bg-line" />;
  const group = (label: string, content: React.ReactNode) => (
    <div role="group" aria-label={label} className="flex items-center gap-0.5">
      <span aria-hidden="true" className="mr-1 text-[10px] font-semibold uppercase tracking-wider text-ink">{label}</span>
      {content}
    </div>
  );

  // The panels are small functions so the quick-access Home tab can reuse the
  // same real controls as the focused File and Edit tabs without copying JSX.
  const workbookTools = () => group(t("sheets.group.workbook"), (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={<Button variant="ghost" size="sm" className="max-w-44 gap-1.5 font-medium" data-testid="sheets-workbook" onMouseDown={(e) => e.preventDefault()} />}
        >
          <KeylineIcon icon={FileSpreadsheet} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span className="truncate">{workbook?.name ?? t("sheets.new")}</span>
          <KeylineIcon icon={ArrowDown} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          <DropdownMenuLabel>{t("sheets.open")}</DropdownMenuLabel>
          {(workbooks ?? []).map((book) => (
            <DropdownMenuItem key={book.id} onClick={() => setSelected(book.id)}>{book.name}</DropdownMenuItem>
          ))}
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => setNewBook(true)}>{t("sheets.new")}</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      {icon("new", t("sheets.new"), FilePlus, () => setNewBook(true), false)}
      {icon("import-excel", t("sheets.importExcel"), Upload, () => excelInput.current?.click(), false)}
      {icon("import-sheets", t("sheets.importFile"), FileArrowDown, () => sheetsInput.current?.click(), false)}
      {icon("export", t("sheets.export"), Download, () => exportLink.current?.click(), selected === null)}
      {icon("export-csv", t("sheets.exportCsv"), Table, () => csvLink.current?.click(), selected === null || activeSheet === null)}
      {icon("export-xlsx", t("sheets.exportXlsx"), FileSpreadsheet, () => xlsxLink.current?.click(), selected === null)}
      {icon("export-ods", t("sheets.exportOds"), FileText, () => odsLink.current?.click(), selected === null)}
    </>
  ));

  const editTools = () => group(t("sheets.group.edit"), (
    <>
      {icon("undo", t("sheets.undo"), Undo, undo, history.length === 0 || busy, undefined, "Control+Z")}
      {icon("redo", t("sheets.redo"), Redo, redo, future.length === 0 || busy, undefined, "Control+Y")}
      {icon("cut", t("sheets.cut"), Scissors, () => { if (copySelection() !== "") clearSelection(); })}
      {icon("copy", t("sheets.copy"), Copy, () => copySelection())}
      {icon("paste", t("sheets.paste"), Clipboard, () => void navigator.clipboard?.readText().then(pasteText).catch(() => undefined))}
      {icon("find", t("sheets.findReplace"), Search, () => setFindOpen(true), false, undefined, "Control+F")}
      {icon("edit-mdx", t("sheets.editMdx"), Code, () => active !== null && beginEdit(active), activeField?.kind !== "mdx" || busy)}
      {icon("delete-row", t("sheets.deleteRow"), X, () => setConfirm({ kind: "rows", id: String(active?.row ?? 1), name: String(active?.row ?? 1) }), sheet === null || active === null)}
    </>
  ));

  const insertTools = () => group(t("sheets.group.insert"), (
    <>
      {icon("add-sheet", t("sheets.addSheet"), Plus, addSheetNow, selected === null)}
      {icon("add-column", t("sheets.addField"), Table, addColumnNow, sheet === null)}
      {icon("chart", t("sheets.chartInsert"), ChartColumn, openChartDialog, sheet === null || selectionLabel === "")}
      {icon("insert-row-above", t("sheets.insertRowAbove"), Plus, () => shiftRowNow(active?.row ?? 1, "insert"), sheet === null || active === null)}
      {icon("insert-row-below", t("sheets.insertRowBelow"), ArrowDown, () => shiftRowNow((active?.row ?? 1) + 1, "insert"), sheet === null || active === null)}
    </>
  ));

  const formatTools = () => group(t("sheets.ribbon.format"), (
    <>
      {icon("bold", t("sheets.bold"), Bold, () => applyStyle({ bold: activeStyle.bold !== true }), sheet === null, activeStyle.bold === true)}
      {icon("italic", t("sheets.italic"), Italic, () => applyStyle({ italic: activeStyle.italic !== true }), sheet === null, activeStyle.italic === true)}
      {icon("underline", t("sheets.underline"), Underline, () => applyStyle({ underline: activeStyle.underline !== true }), sheet === null, activeStyle.underline === true)}
      <NativeSelect
        aria-label={t("sheets.font")}
        className="w-24 [&_select]:h-8"
        value={activeStyle.fontFamily ?? "sans"}
        disabled={sheet === null}
        data-field="fontFamily"
        data-testid="sheets-font"
        onChange={(e) => applyStyle({ fontFamily: e.target.value as FontFamily })}
      >
        {FONT_FAMILIES.map((family) => (
          <NativeSelectOption key={family} value={family}>{t(fontFamilyKeys[family])}</NativeSelectOption>
        ))}
      </NativeSelect>
      <NativeSelect
        aria-label={t("sheets.fontSize")}
        className="w-16 [&_select]:h-8"
        value={String(activeStyle.fontSize ?? 12)}
        disabled={sheet === null}
        data-field="fontSize"
        data-testid="sheets-font-size"
        onChange={(e) => applyStyle({ fontSize: Number(e.target.value) as FontSize })}
      >
        {FONT_SIZES.map((size) => (
          <NativeSelectOption key={size} value={String(size)}>{size}</NativeSelectOption>
        ))}
      </NativeSelect>
      {(["left", "center", "right"] as Alignment[]).map((align) =>
        icon(
          `align-${align}`,
          t(align === "left" ? "sheets.alignLeft" : align === "center" ? "sheets.alignCenter" : "sheets.alignRight"),
          align === "left" ? TextAlignStart : align === "center" ? TextAlignCenter : TextAlignEnd,
          () => applyStyle({ align }),
          sheet === null,
          (activeStyle.align ?? "left") === align,
        ),
      )}
      <NativeSelect
        aria-label={t("sheets.numberFormat")}
        className="w-24 [&_select]:h-8"
        value={activeStyle.numberFormat ?? "auto"}
        disabled={sheet === null}
        onChange={(e) => applyStyle({ numberFormat: e.target.value as NumberFormat })}
      >
        {NUMBER_FORMATS.map((format) => (
          <NativeSelectOption key={format} value={format}>{t(numberFormatKeys[format])}</NativeSelectOption>
        ))}
      </NativeSelect>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={<Button variant="ghost" size="sm" aria-label={t("sheets.textColor")} onMouseDown={(e) => e.preventDefault()} />}
        >
          <KeylineIcon icon={MoreVertical} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("sheets.textColor")}
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          {palette.map((paint) => (
            <DropdownMenuItem key={paint.value || "auto"} onClick={() => applyStyle({ color: paint.value })}>{t(paint.label)}</DropdownMenuItem>
          ))}
          <DropdownMenuSeparator />
          <DropdownMenuLabel>{t("sheets.fillColor")}</DropdownMenuLabel>
          {palette.map((paint) => (
            <DropdownMenuItem key={paint.value || "auto"} onClick={() => applyStyle({ fill: paint.value })}>{t(paint.label)}</DropdownMenuItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
      {icon("merge-cells", t("sheets.mergeCells"), Plus, mergeSelection, sheet === null || active === null)}
      {icon("unmerge-cells", t("sheets.unmergeCells"), X, () => setConfirm({ kind: "unmerge", id: String(active?.row ?? 1), name: t("sheets.unmergeCells") }), activeCellData?.merge?.rowspan === undefined)}
    </>
  ));

  const viewTools = () => group(t("sheets.group.view"), (
    <>
      {icon("freeze-row", t("sheets.freezeRow"), ArrowUpDown, () => toggleFreeze("row"), sheet === null, sheet?.frozenRow === true)}
      {icon("freeze-column", t("sheets.freezeColumn"), TextAlignStart, () => toggleFreeze("column"), sheet === null, sheet?.frozenColumn === true)}
    </>
  ));

  const dataTools = () => group(t("sheets.group.data"), (
    <>
      {icon("sort-asc", t("sheets.sortAsc"), ArrowUpDown, () => sortActive("asc"), activeField === null || activeField.kind === "formula" || activeField.kind === "mdx")}
      {icon("sort-desc", t("sheets.sortDesc"), ArrowDown, () => sortActive("desc"), activeField === null || activeField.kind === "formula" || activeField.kind === "mdx")}
      {icon("filter", t("sheets.filter"), Filter, () => setFilter(window.prompt(t("sheets.filterHint")) ?? ""), sheet === null || busy)}
      {icon("show-all", t("sheets.showAll"), X, () => setFilter(""), filter === "")}
    </>
  ));

  const helpTools = () => (
    <Button
      variant="ghost"
      size="sm"
      aria-label={t("sheets.help")}
      onClick={() => window.open(`${HANDBOOK_BASE}manual/sheets/`, "_blank", "noopener")}
    >
      <KeylineIcon icon={CircleQuestion} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("sheets.help")}
    </Button>
  );

  return (
    <div aria-busy={busy}>
      <PaneHeader title={t("sheets.title")} summary={t("sheets.summary")} />
      <div className="flex h-[min(78dvh,820px)] min-h-[560px] flex-col overflow-hidden rounded-card border border-line bg-surface shadow-card">
        {/* One ribbon: every command from the old menus is a panel behind a
         * tab here. Home keeps the quick-access groups; the focused tabs
         * group the very same real controls by where they used to live. */}
        <Tabs value={ribbonTab} onValueChange={(id) => setRibbonTab(id as RibbonTabId)} className="shrink-0 gap-0 border-b border-hair bg-surface">
          <div className="flex items-center gap-1 border-b border-hair px-2 py-1.5 sm:px-3">
            <TabsList aria-label={t("sheets.ribbon.tabs")} className="min-w-0 overflow-x-auto p-0.5">
              {RIBBON_TABS.map(([id, label]) => (
                <TabsTrigger key={id} value={id} data-tab={id} className="py-1 whitespace-nowrap">
                  {t(label)}
                </TabsTrigger>
              ))}
            </TabsList>
            <span className="ml-auto truncate px-2 text-[11px] text-ink">{workbook?.name ?? ""}</span>
          </div>
          <TabsContent
            value={ribbonTab}
            className="flex min-h-14 shrink-0 flex-wrap items-center gap-x-2 gap-y-1.5 bg-surface px-2 py-2 sm:px-3"
            data-testid="sheets-toolbar"
          >
            {ribbonTab === "file" && workbookTools()}
            {ribbonTab === "home" && (
              <>
                {workbookTools()}
                {rule}
                {editTools()}
              </>
            )}
            {ribbonTab === "edit" && editTools()}
            {ribbonTab === "insert" && insertTools()}
            {ribbonTab === "format" && formatTools()}
            {ribbonTab === "data" && dataTools()}
            {ribbonTab === "view" && viewTools()}
            {ribbonTab === "help" && helpTools()}
          </TabsContent>
        </Tabs>

        <div className="relative flex h-9 shrink-0 items-stretch border-b border-hair bg-surface focus-within:z-30">
              <input
                className={cn("w-20 shrink-0 border-r border-line bg-transparent px-2 text-center font-mono text-[12px] outline-none", nameBox !== "" && "text-accent")}
                aria-label={t("sheets.nameBox")}
                data-testid="sheets-name-box"
                value={nameDraft ?? nameBox}
                onChange={(e) => setNameDraft(e.target.value)}
                onBlur={() => setNameDraft(null)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    goTo(e.currentTarget.value);
                    setNameDraft(null);
                  }
                }}
              />
              <span aria-hidden="true" className="flex w-9 shrink-0 items-center justify-center font-serif text-[15px] italic text-accent">fx</span>
              {activeField !== null && (isFormula(activeField, activeRaw) || begun === activeKey) ? (
                <FormulaBar key={activeKey} helper={help} label={t("sheets.formula")} value={formulaText} writing={begun === activeKey} onDraft={draftActive} onSave={saveActive} onCancel={dropActive} />
              ) : (
                <input
                  className="min-w-0 flex-1 bg-transparent px-1 text-[13px] outline-none placeholder:text-faint"
                  aria-label={t("sheets.formula")}
                  placeholder={t("sheets.formula")}
                  value={formulaText}
                  disabled={activeField === null}
                  onChange={(e) => draftActive(e.target.value)}
                  onBlur={() => {
                    // The editor for formulas is taking this box's place.
                    if (!giving.current) saveActive();
                    giving.current = false;
                  }}
                  onKeyDown={(e) => {
                    if (e.key !== "Enter" && e.key !== "Escape") return;
                    e.preventDefault();
                    if (e.key === "Escape") dropActive();
                    e.currentTarget.blur();
                  }}
                />
              )}
              {editingMdx !== null && (
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  className="mr-1 shrink-0 self-center"
                  disabled={busy}
                  onClick={() => {
                    const field = sheet?.fields.find((f) => f.id === editingMdx.field);
                    if (field !== undefined) void commitValue(field, editingMdx.row, editingMdx.source);
                  }}
                >
                  {t("sheets.apply")}
                </Button>
              )}
            </div>

            <Grid
              key={shownSheet}
              handle={grid}
              fields={fields}
              rows={view}
              merges={merges}
              chosen={active}
              range={area ?? { top: 0, bottom: -1, left: -1, right: -1 }}
              drafts={drafts}
              mdx={editingMdx}
              frozenRow={sheet?.frozenRow === true}
              frozenColumn={sheet?.frozenColumn === true}
              helper={help}
              actions={actions}
              onKeyDown={onGridKeyDown}
              onCopy={(e) => {
                const text = copySelection();
                if (text === "") return;
                e.clipboardData.setData("text/plain", text);
                e.preventDefault();
              }}
              onCut={(e) => {
                const text = copySelection();
                if (text === "") return;
                e.clipboardData.setData("text/plain", text);
                e.preventDefault();
                clearSelection();
              }}
              onPaste={(e) => {
                const text = e.clipboardData.getData("text/plain");
                if (text !== "") {
                  e.preventDefault();
                  pasteText(text);
                }
              }}
            />

            {chartViews.length > 0 && (
              <section
                aria-label={t("sheets.charts")}
                data-testid="sheets-charts"
                className="flex max-h-60 shrink-0 flex-wrap items-start gap-3 overflow-auto border-t border-hair bg-sunk px-3 py-2"
              >
                {chartViews.map(({ chart, labels, series }) => (
                  <article
                    key={chart.id}
                    data-chart-id={chart.id}
                    className="w-80 max-w-full shrink-0 rounded-control border border-line bg-surface p-2 shadow-card"
                  >
                    <header className="mb-1 flex items-center gap-2">
                      <span className="min-w-0 flex-1 truncate text-[12px] font-medium">{chart.title === "" ? t("sheets.chart") : chart.title}</span>
                      <span className="shrink-0 text-[10px] uppercase tracking-wider text-ink">{t(CHART_TYPE_KEYS[chart.type])}</span>
                      <Button
                        variant="ghost"
                        size="icon-xs"
                        aria-label={`${t("sheets.chartRemove")} ${chart.title}`}
                        title={t("sheets.chartRemove")}
                        disabled={busy}
                        onClick={() => removeChartNow(chart)}
                      >
                        <KeylineIcon icon={X} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                      </Button>
                    </header>
                    <SheetChart type={chart.type} labels={labels} series={series} title={chart.title} emptyLabel={t("sheets.chartEmpty")} />
                  </article>
                ))}
              </section>
            )}

            <div className="flex shrink-0 flex-wrap items-center gap-2 border-t border-hair bg-surface px-2 py-1.5">
              {filter !== "" && (
                <Badge variant="local">
                  {t("sheets.filterHint")} {filter}
                  <BadgeRemove aria-label={t("sheets.showAll")} onClick={() => setFilter("")} />
                </Badge>
              )}
              <Input
                ref={columnInput}
                className="h-8 w-40 text-[12px]"
                aria-label={t("sheets.name")}
                placeholder={t("sheets.name")}
                value={newField}
                disabled={sheet === null}
                onChange={(e) => setNewField(e.target.value)}
              />
              <NativeSelect
                aria-label={t("sheets.kind")}
                className="w-28 [&_select]:h-8"
                value={fieldKind}
                disabled={sheet === null}
                onChange={(e) => setFieldKind(e.target.value as (typeof KINDS)[number])}
              >
                {KINDS.map((kind) => (
                  <NativeSelectOption key={kind} value={kind}>{kind}</NativeSelectOption>
                ))}
              </NativeSelect>
              <Button type="button" variant="ghost" size="sm" disabled={busy || sheet === null || newField.trim() === ""} onClick={createColumn}>
                {t("sheets.addField")}
              </Button>
              <Button type="button" variant="ghost" size="sm" disabled={sheet === null} onClick={() => setFilter(window.prompt(t("sheets.filterHint")) ?? "")}>
                <KeylineIcon icon={Filter} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                {t("sheets.filter")}
              </Button>
            </div>

        <div className="flex h-9 shrink-0 flex-wrap items-center gap-2 border-t border-hair bg-surface px-3 text-[12px]">
          {error !== "" ? (
            <span role="alert" className="min-w-0 flex-1 truncate text-crit">{error}</span>
          ) : (
            <span role="status" className="min-w-0 flex-1 truncate text-ink">
              {message}
              {message !== "" && aggregate !== null ? " · " : ""}
              {aggregate !== null && `${t("sheets.sum")}: ${aggregate.sum.toLocaleString("en-US", { maximumFractionDigits: 2 })} · ${t("sheets.average")}: ${aggregate.average.toLocaleString("en-US", { maximumFractionDigits: 2 })} · ${t("sheets.count")}: ${aggregate.count}`}
            </span>
          )}
          {workbooks !== null && workbooks.length === 0 && <span className="text-ink">{t("sheets.empty")}</span>}
        </div>

        <div role="tablist" aria-label={t("sheets.sheets")} className="flex h-10 shrink-0 items-center gap-1 border-t border-line bg-surface px-2">
          {sheets.map((item) => (
            <button
              key={item.id}
              type="button"
              role="tab"
              aria-selected={item.id === activeSheet}
              className={cn(
                "h-7 rounded-[4px] border-b-2 px-3 text-[12px] transition-colors focus-visible:outline-2 focus-visible:outline-accent",
                item.id === activeSheet ? "border-accent bg-accent-wash font-medium text-accent" : "border-transparent text-ink hover:bg-sunk",
              )}
              onClick={() => {
                void book.open(item.id).catch((e: unknown) => setError(String(e)));
                setEditingMdx(null);
                setFilter("");
              }}
              onDoubleClick={() => setRename({ kind: "sheet", id: item.id, value: item.name })}
            >
              {item.name}
              {item.id === activeSheet && (
                <span
                  role="button"
                  tabIndex={0}
                  aria-label={`${t("sheets.delete")} ${item.name}`}
                  className="ml-1.5 text-glyph hover:text-crit"
                  onClick={(e) => {
                    e.stopPropagation();
                    setConfirm({ kind: "sheet", id: item.id, name: item.name });
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") setConfirm({ kind: "sheet", id: item.id, name: item.name });
                  }}
                >
                  ×
                </span>
              )}
            </button>
          ))}
          {icon("add-sheet-tab", t("sheets.addSheet"), Plus, addSheetNow, selected === null || busy)}
        </div>
      </div>

      <input
        ref={excelInput}
        type="file"
        className="hidden"
        accept=".xlsx,.xlsm,.xls"
        onChange={(e) => {
          upload("excel", e.target.files?.[0]);
          e.target.value = "";
        }}
      />
      <input
        ref={sheetsInput}
        type="file"
        className="hidden"
        accept=".sheets"
        onChange={(e) => {
          upload("sheets", e.target.files?.[0]);
          e.target.value = "";
        }}
      />
      {/* The ribbon's export icon clicks this anchor, so the browser's
       * download keeps the service's own filename and credentials. */}
      <a
        ref={exportLink}
        className="hidden"
        href={selected === null ? undefined : `${API}/workbooks/${selected}/export`}
        download={selected === null ? undefined : `${selected}.sheets`}
        aria-label={t("sheets.export")}
      />
      <a
        ref={csvLink}
        className="hidden"
        href={selected === null || activeSheet === null ? undefined : `${API}/workbooks/${selected}/sheets/${activeSheet}/export.csv`}
        download={activeSheet === null ? undefined : `${activeSheet}.csv`}
        aria-label={t("sheets.exportCsv")}
      />
      <a
        ref={xlsxLink}
        className="hidden"
        href={selected === null ? undefined : `${API}/workbooks/${selected}/export.xlsx`}
        download={selected === null ? undefined : `${selected}.xlsx`}
        aria-label={t("sheets.exportXlsx")}
      />
      <a
        ref={odsLink}
        className="hidden"
        href={selected === null ? undefined : `${API}/workbooks/${selected}/export.ods`}
        download={selected === null ? undefined : `${selected}.ods`}
        aria-label={t("sheets.exportOds")}
      />

      <Dialog open={chartOpen} onOpenChange={setChartOpen} labelledBy={`${titleId}-chart`}>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            insertChartNow();
          }}
        >
          <DialogHeader><DialogTitle id={`${titleId}-chart`}>{t("sheets.chartInsert")}</DialogTitle></DialogHeader>
          <DialogBody className="space-y-2">
            <NativeSelect
              aria-label={t("sheets.chartType")}
              data-testid="sheets-chart-type"
              className="w-full [&_select]:h-8"
              value={chartType}
              disabled={busy}
              onChange={(e) => setChartType(e.target.value as ChartType)}
            >
              {CHART_TYPES.map((type) => (
                <NativeSelectOption key={type} value={type}>{t(CHART_TYPE_KEYS[type])}</NativeSelectOption>
              ))}
            </NativeSelect>
            <Input
              aria-label={t("sheets.chartRange")}
              data-testid="sheets-chart-range"
              placeholder={t("sheets.chartRangeHint")}
              value={chartRange}
              disabled={busy}
              onChange={(e) => setChartRange(e.target.value)}
            />
            <Input
              aria-label={t("sheets.chartTitle")}
              data-testid="sheets-chart-title"
              value={chartTitle}
              disabled={busy}
              onChange={(e) => setChartTitle(e.target.value)}
            />
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={() => setChartOpen(false)}>{t("sheets.cancel")}</Button>
            <Button type="submit" disabled={busy || chartRange.trim() === ""}>{t("sheets.chartInsert")}</Button>
          </DialogFooter>
        </form>
      </Dialog>

      <Dialog open={newBook} onOpenChange={setNewBook} labelledBy={titleId}>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (newName.trim() === "" || busy) return;
            const name = newName;
            setNewBook(false);
            void createNewWorkbook(name);
          }}
        >
          <DialogHeader><DialogTitle id={titleId}>{t("sheets.new")}</DialogTitle></DialogHeader>
          <DialogBody>
            <Input
              autoFocus
              aria-label={t("sheets.name")}
              placeholder={t("sheets.name")}
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
            />
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={() => setNewBook(false)}>{t("sheets.cancel")}</Button>
            <Button type="submit" disabled={newName.trim() === "" || busy}>{t("sheets.new")}</Button>
          </DialogFooter>
        </form>
      </Dialog>

      <Dialog open={findOpen} onOpenChange={setFindOpen} labelledBy={`${titleId}-find`}>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            const next = findIndex + 1;
            setFindIndex(next);
            const match = matches[next % Math.max(1, matches.length)];
            if (match !== undefined) {
              select(match);
              grid.current?.focus(match, false);
            }
          }}
        >
          <DialogHeader><DialogTitle id={`${titleId}-find`}>{t("sheets.findReplace")}</DialogTitle></DialogHeader>
          <DialogBody className="space-y-2">
            <Input
              autoFocus
              aria-label={t("sheets.find")}
              placeholder={t("sheets.find")}
              value={findText}
              onChange={(e) => { setFindText(e.target.value); setFindIndex(-1); }}
            />
            <Input
              aria-label={t("sheets.replace")}
              placeholder={t("sheets.replace")}
              value={replaceText}
              onChange={(e) => setReplaceText(e.target.value)}
            />
            <p className="text-[12px] text-ink">{findText.trim() === "" ? "" : matches.length === 0 ? t("sheets.noMatches") : t("sheets.matchCount", { count: matches.length })}</p>
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={() => setFindOpen(false)}>{t("sheets.cancel")}</Button>
            <Button type="submit" variant="ghost" disabled={matches.length === 0}>{t("sheets.nextMatch")}</Button>
            <Button type="button" disabled={matches.length === 0 || replaceText === ""} onClick={replaceAll}>{t("sheets.replaceAll")}</Button>
          </DialogFooter>
        </form>
      </Dialog>

      <Dialog open={rename !== null} onOpenChange={(open) => { if (!open) setRename(null); }} labelledBy={`${titleId}-rename`}>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            doRename();
          }}
        >
          <DialogHeader><DialogTitle id={`${titleId}-rename`}>{t(rename?.kind === "sheet" ? "sheets.renameSheet" : "sheets.renameColumn")}</DialogTitle></DialogHeader>
          <DialogBody>
            <Input
              autoFocus
              aria-label={t("sheets.name")}
              value={rename?.value ?? ""}
              onChange={(e) => setRename(rename === null ? null : { ...rename, value: e.target.value })}
            />
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={() => setRename(null)}>{t("sheets.cancel")}</Button>
            <Button type="submit" disabled={rename === null || rename.value.trim() === ""}>{t("sheets.apply")}</Button>
          </DialogFooter>
        </form>
      </Dialog>

      <Dialog open={confirm !== null} onOpenChange={(open) => { if (!open) setConfirm(null); }} labelledBy={`${titleId}-confirm`}>
        <DialogHeader>
          <DialogTitle id={`${titleId}-confirm`}>
            {confirm?.kind === "unmerge"
              ? t("sheets.unmergeCells")
              : t(confirm?.kind === "sheet" ? "sheets.deleteSheet" : confirm?.kind === "rows" ? "sheets.deleteRows" : "sheets.deleteColumn", { name: confirm?.name ?? "" })}
          </DialogTitle>
        </DialogHeader>
        <DialogBody><p className="text-[13px] text-ink">{t("sheets.confirmDelete")}</p></DialogBody>
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={() => setConfirm(null)}>{t("sheets.cancel")}</Button>
          <Button type="button" onClick={doDelete}>{t(confirm?.kind === "unmerge" ? "sheets.unmergeCells" : "sheets.delete")}</Button>
        </DialogFooter>
      </Dialog>
    </div>
  );
}
