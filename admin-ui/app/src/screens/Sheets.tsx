/* LosOS Sheets: the client-rendered grid and SQL view of one libSQL file.
 *
 * Every byte on this page comes from /sheets/api/, which nginx proxies to
 * the hardened losos-sheets service on a Unix socket. The grid is React
 * state; nothing is server-rendered. The two Rust pieces imported below run
 * in WebAssembly here: the formula engine from backend/sheets-core and the
 * MDX renderer from backend/mdx, whose sanitizer is the only thing that
 * ever turns a cell's MDX source into HTML.
 *
 * The page is a spreadsheet workspace in the look of LosOS Office: a menu
 * bar and a ribbon of ghost icon buttons sit over one framed document with
 * the name box, formula bar, grid and sheet tabs. Under CSP there is no
 * style="" attribute: formatting is a fixed palette of classes generated
 * from the literal strings below, and its source lives in the workbook's
 * cell_styles table, so it travels with a .sheets file.
 */

import * as React from "react";
import { useSearchParams } from "react-router-dom";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  Add01Icon,
  ArrowDown01Icon,
  ArrowUpDownIcon,
  Cancel01Icon,
  ClipboardIcon,
  Copy01Icon,
  Download02Icon,
  FileAddIcon,
  FileInputIcon,
  FileSpreadsheetIcon,
  FilterIcon,
  MoreVerticalIcon,
  PresentationBarChart01Icon,
  RedoIcon,
  ScissorsIcon,
  Search01Icon,
  Table01Icon,
  TextAlignCenterIcon,
  TextAlignLeftIcon,
  TextAlignRightIcon,
  TextBoldIcon,
  TextItalicIcon,
  TextUnderlineIcon,
  UndoIcon,
  Upload01Icon,
} from "@hugeicons/core-free-icons";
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
import { HANDBOOK_BASE } from "@/lib/handbook";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { loadMdx, renderMdx, type Resolver } from "@/mdx/wasm";
import { PaneHeader } from "@/screens/settings/rows";
import { CHART_TYPE_KEYS, SheetChart } from "@/sheets/chart";
import {
  addField,
  addSheet,
  clearMerge,
  createWorkbook,
  deleteChart,
  listCharts,
  listRows,
  listSheets,
  listWorkbooks,
  putCell,
  putChart,
  putStyles,
  removeField,
  removeSheet,
  setMerge,
  shiftRow,
  updateField,
  updateSheet,
  type Workbook,
} from "@/sheets/api";
import type {
  Alignment,
  CellRef,
  CellStyle,
  Chart,
  ChartRange,
  ChartType,
  Field,
  FontFamily,
  FontSize,
  GridRow,
  HistoryEntry,
  NumberFormat,
  SheetInfo,
} from "@/sheets/types";
import { CHART_TYPES, FONT_FAMILIES, FONT_SIZES, KINDS, NUMBER_FORMATS } from "@/sheets/types";
import { formulaValue } from "@/sheets/wasm";

const API = "/sheets/api";
const MAX_PASTE = 500;

/* A fixed palette: only these values are ever sent to the service and only
 * these literal class names reach Tailwind. Nothing user-typed becomes CSS. */
const PALETTE: { value: string; label: MessageKey; text: string; fill: string }[] = [
  { value: "", label: "sheets.colorAutomatic", text: "", fill: "" },
  { value: "#b42318", label: "sheets.colorRed", text: "text-[#b42318]", fill: "bg-[#fee4e2]" },
  { value: "#067647", label: "sheets.colorGreen", text: "text-[#067647]", fill: "bg-[#dcfae6]" },
  { value: "#175cd3", label: "sheets.colorBlue", text: "text-[#175cd3]", fill: "bg-[#d1e9ff]" },
  { value: "#dc6803", label: "sheets.colorYellow", text: "text-[#dc6803]", fill: "bg-[#fef0c7]" },
  { value: "#101828", label: "sheets.colorBlack", text: "text-[#101828]", fill: "bg-[#eaecf0]" },
];
const ALIGN_CLASSES: Record<Alignment, string> = {
  left: "text-left",
  center: "text-center",
  right: "text-right",
};
const NUMBER_FORMAT_KEYS: Record<NumberFormat, MessageKey> = {
  auto: "sheets.numAuto",
  number: "sheets.numNumber",
  percent: "sheets.numPercent",
  currency: "sheets.numCurrency",
  date: "sheets.numDate",
};
/* The Office bars use a NativeSelect for choices like a paragraph style;
 * the font controls below follow that pattern. Values are named, never raw
 * CSS, and every size has a literal class so CSP needs no style attribute. */
const FONT_FAMILY_KEYS: Record<FontFamily, MessageKey> = {
  sans: "sheets.fontSans",
  serif: "sheets.fontSerif",
  mono: "sheets.fontMono",
};
const FONT_FAMILY_CLASSES: Record<FontFamily, string> = {
  sans: "font-sans",
  serif: "font-serif",
  mono: "font-mono",
};
const FONT_SIZE_CLASSES: Record<FontSize, string> = {
  8: "text-[8px]",
  9: "text-[9px]",
  10: "text-[10px]",
  11: "text-[11px]",
  12: "text-[12px]",
  14: "text-[14px]",
  16: "text-[16px]",
  18: "text-[18px]",
  20: "text-[20px]",
  24: "text-[24px]",
};
const HISTORY_LIMIT = 60;

/* A cell has no vault to resolve a [[note]] or an attachment against, so
 * those resolve to nothing; ordinary links keep their path the way Notes
 * and Slides resolve one. The crate's allowlist still strips hostile URLs. */
const CELL_RESOLVER: Resolver = {
  note: () => null,
  file: () => null,
  href: (path, sub) => {
    const safe = /^(https?:\/\/|\/|#|\.\/)/i.test(path) ? path : "#";
    return sub === "" ? safe : `${safe}#${encodeURIComponent(sub)}`;
  },
};

function show(value: unknown): string {
  if (value === null || value === undefined) return "";
  if (typeof value === "object") return JSON.stringify(value);
  return String(value);
}

/** A, B, … Z, AA, … as in a spreadsheet's column headers. */
function columnLetter(index: number): string {
  let out = "";
  for (let n = index; n >= 0; n = Math.floor(n / 26) - 1) out = String.fromCharCode(65 + (n % 26)) + out;
  return out;
}

function columnIndex(reference: string): number {
  const letters = reference.trim().toUpperCase().replace(/[^A-Z]/g, "");
  let index = 0;
  for (const char of letters) index = index * 26 + char.charCodeAt(0) - 64;
  return index - 1;
}

/** Turns an A1-style rectangle into a chart range of real field ids. The
 * dialog pre-fills it from the grid's selection, but it stays editable. */
function parseRange(text: string, fields: Field[]): ChartRange | null {
  const match = /^([A-Za-z]+)(\d+)\s*:\s*([A-Za-z]+)(\d+)$/.exec(text.trim());
  if (match === null) return null;
  const first = columnIndex(match[1]!);
  const last = columnIndex(match[3]!);
  const from = Number(match[2]);
  const to = Number(match[4]);
  if (first < 0 || last < 0 || !Number.isSafeInteger(from) || !Number.isSafeInteger(to)) return null;
  const startRow = Math.min(from, to);
  const endRow = Math.max(from, to);
  if (startRow < 1 || endRow > 1_000_000 || endRow - startRow >= 500) return null;
  const picked = fields.slice(Math.min(first, last), Math.max(first, last) + 1);
  if (picked.length === 0) return null;
  return { startRow, endRow, fields: picked.map((f) => f.id) };
}

function displayed(value: unknown, format?: NumberFormat): string {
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

function convert(raw: string, kind: Field["kind"]): unknown {
  if (kind === "number") return raw.trim() === "" ? null : Number(raw);
  if (kind === "boolean") return raw === "true";
  return raw;
}

function styleClasses(style?: CellStyle): string {
  return cn(
    style?.bold === true && "font-semibold",
    style?.italic === true && "italic",
    style?.underline === true && "underline",
    style?.color !== undefined && style.color !== "" && PALETTE.find((p) => p.value === style.color)?.text,
    style?.fill !== undefined && style.fill !== "" && PALETTE.find((p) => p.value === style.fill)?.fill,
    style?.align !== undefined && ALIGN_CLASSES[style.align],
    style?.fontFamily !== undefined && FONT_FAMILY_CLASSES[style.fontFamily],
    style?.fontSize !== undefined && FONT_SIZE_CLASSES[style.fontSize],
  );
}

function MdxCell({ source }: { source: string }) {
  const [html, setHtml] = React.useState("");
  React.useEffect(() => {
    let live = true;
    setHtml("");
    void loadMdx()
      .then(() => {
        const rendered = renderMdx(source, "mdx", CELL_RESOLVER);
        if (live) setHtml(rendered.html);
      })
      .catch(() => {
        if (live) setHtml("");
      });
    return () => {
      live = false;
    };
  }, [source]);
  // `html` is the allowlist output of losos-mdx's sanitizer, compiled to
  // wasm from the same crate the service renders with. No script, event
  // handler or style attribute can survive it.
  return <div data-testid="sheets-mdx" className="mdx-document text-[13px]" dangerouslySetInnerHTML={{ __html: html }} />;
}

interface MenuItem {
  label?: string;
  onSelect?: () => void;
  disabled?: boolean;
  separator?: boolean;
  keys?: string;
  checked?: boolean;
}

export default function Sheets() {
  const t = useT();
  const titleId = React.useId();
  const [search] = useSearchParams();
  const [workbooks, setWorkbooks] = React.useState<Workbook[] | null>(null);
  // The files bar's New workbook lands here with the id the API just made.
  const [selected, setSelected] = React.useState<string | null>(search.get("workbook"));
  const [sheets, setSheets] = React.useState<SheetInfo[]>([]);
  const [activeSheet, setActiveSheet] = React.useState<string | null>(null);
  const [rows, setRows] = React.useState<GridRow[]>([]);
  const [cell, setCell] = React.useState<CellRef | null>(null);
  const [anchor, setAnchor] = React.useState<CellRef | null>(null);
  const [editing, setEditing] = React.useState(false);
  const [editingMdx, setEditingMdx] = React.useState<{ row: number; field: string; source: string } | null>(null);
  const [drafts, setDrafts] = React.useState<Record<string, string>>({});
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
  const [ribbonTab, setRibbonTab] = React.useState<"home" | "insert" | "format" | "view">("home");
  const [charts, setCharts] = React.useState<Chart[]>([]);
  const [chartOpen, setChartOpen] = React.useState(false);
  const [chartType, setChartType] = React.useState<ChartType>("bar");
  const [chartRange, setChartRange] = React.useState("");
  const [chartTitle, setChartTitle] = React.useState("");
  const excelInput = React.useRef<HTMLInputElement>(null);
  const sheetsInput = React.useRef<HTMLInputElement>(null);
  const columnInput = React.useRef<HTMLInputElement>(null);
  const exportLink = React.useRef<HTMLAnchorElement>(null);
  const csvLink = React.useRef<HTMLAnchorElement>(null);
  const gridRef = React.useRef<HTMLDivElement>(null);
  const dragging = React.useRef(false);
  const shiftRef = React.useRef(false);
  const shiftClick = React.useRef(false);
  const committing = React.useRef(new Set<string>());
  const clipboard = React.useRef<{ values: string[][]; styles: (CellStyle | null)[][]; height: number; width: number } | null>(null);
  // The fill handle reuses the grid's mousedown/mouseenter/mouseup events.
  const filling = React.useRef(false);
  const fillSource = React.useRef<CellRef | null>(null);
  const fillTargets = React.useRef<CellRef[]>([]);

  const sheet = sheets.find((s) => s.id === activeSheet) ?? null;
  const workbook = workbooks?.find((b) => b.id === selected) ?? null;
  const fields = sheet?.fields ?? [];

  // The rows the grid draws: what the API holds, then enough empty rows to
  // read as a spreadsheet. Writing one asks the service to insert it.
  const lastRow = rows.reduce((max, row) => Math.max(max, row._row), 0);
  const baseRows: GridRow[] =
    rows.length === 0
      ? Array.from({ length: 10 }, (_, i) => ({ _row: i + 1, cells: {} }))
      : [...rows, ...Array.from({ length: 8 }, (_, i) => ({ _row: lastRow + i + 1, cells: {} }))];
  const shownRows = filter.trim() === ""
    ? baseRows
    : baseRows.filter((row) =>
        fields.some((f) => show(row.cells[f.column]?.raw ?? row.cells[f.column]?.value).toLowerCase().includes(filter.trim().toLowerCase())),
      );

  const active = cell ?? (shownRows[0] !== undefined && fields[0] !== undefined ? { row: shownRows[0]._row, fieldId: fields[0].id } : null);
  const activeField = fields.find((f) => f.id === active?.fieldId) ?? null;
  const activeRow = shownRows.find((r) => r._row === active?.row) ?? null;
  const activeKey = active === null ? "" : `${active.row}:${active.fieldId}`;
  const activeCellData = activeField !== null && activeRow !== null ? activeRow.cells[activeField.column] : undefined;
  const activeRaw = show(activeCellData?.raw ?? "");
  const activeStyle = activeCellData?.style ?? {};
  const formulaText = drafts[activeKey] ?? activeRaw;
  const nameBox = active !== null && activeField !== null && sheet !== null ? `${columnLetter(fields.indexOf(activeField))}${active.row}` : "";

  // The rectangular selection. A single cell is a range of one.
  const allRows = rows.length > 0 ? rows : baseRows;
  const rowPosition = (value: number) => Math.max(0, allRows.findIndex((r) => r._row === value));
  const loRow = Math.min(rowPosition(anchor?.row ?? active?.row ?? 1), rowPosition(active?.row ?? 1));
  const hiRow = Math.max(rowPosition(anchor?.row ?? active?.row ?? 1), rowPosition(active?.row ?? 1));
  const loCol = Math.min(anchor !== null ? Math.max(0, fields.findIndex((f) => f.id === anchor.fieldId)) : Math.max(0, fields.findIndex((f) => f.id === active?.fieldId)), Math.max(0, fields.findIndex((f) => f.id === active?.fieldId)));
  const hiCol = Math.max(anchor !== null ? Math.max(0, fields.findIndex((f) => f.id === anchor.fieldId)) : Math.max(0, fields.findIndex((f) => f.id === active?.fieldId)), Math.max(0, fields.findIndex((f) => f.id === active?.fieldId)));
  const rangeRows = allRows.slice(loRow, hiRow + 1);
  const rangeFields = fields.slice(loCol, hiCol + 1);
  const inRange = (ref: CellRef) => ref.row >= (rangeRows[0]?._row ?? 0) && ref.row <= (rangeRows[rangeRows.length - 1]?._row ?? 0) && rangeFields.some((f) => f.id === ref.fieldId);

  const aggregate = React.useMemo(() => {
    const numbers: number[] = [];
    for (const row of rangeRows) {
      for (const field of rangeFields) {
        if (field.kind !== "number" && field.kind !== "formula") continue;
        const raw = row.cells[field.column]?.value ?? row.cells[field.column]?.raw;
        if (raw === null || raw === undefined || raw === "") continue;
        const value = typeof raw === "number" ? raw : Number(raw);
        if (Number.isFinite(value)) numbers.push(value);
      }
    }
    if (numbers.length === 0) return null;
    const sum = numbers.reduce((a, b) => a + b, 0);
    return { count: numbers.length, sum, average: sum / numbers.length };
  }, [rangeRows, rangeFields]);

  // The dialog opens with the grid's current rectangle in A1 notation.
  const selectionLabel = rangeRows.length === 0 || rangeFields.length === 0
    ? ""
    : `${columnLetter(loCol)}${rangeRows[0]!._row}:${columnLetter(hiCol)}${rangeRows[rangeRows.length - 1]!._row}`;

  // A chart's definition says which cells to read; this is the live view of
  // it. No cached values: editing a cell recomputes the very next render
  // after the grid reloads, and a .sheets import keeps the same field ids.
  const chartViews = React.useMemo(() => {
    return charts.map((chart) => {
      const picked = chart.range.fields
        .map((id) => fields.find((f) => f.id === id))
        .filter((f): f is Field => f !== undefined);
      const labelField = picked.length > 1 ? picked[0] : undefined;
      const seriesFields = labelField === undefined ? picked : picked.slice(1);
      const pickedRows = rows
        .filter((row) => row._row >= chart.range.startRow && row._row <= chart.range.endRow)
        .sort((a, b) => a._row - b._row);
      const labels = pickedRows.map((row) => {
        const cell = labelField === undefined ? undefined : row.cells[labelField.column];
        const name = show(cell?.value ?? cell?.raw ?? "");
        return name === "" ? String(row._row) : name;
      });
      const series = seriesFields.map((field) => ({
        name: field.name,
        values: pickedRows.map((row) => {
          const cell = row.cells[field.column];
          const raw = cell?.value ?? cell?.raw;
          const number = typeof raw === "number" ? raw : Number(raw);
          return Number.isFinite(number) ? number : 0;
        }),
      }));
      return { chart, labels, series };
    });
  }, [charts, rows, fields]);

  const matches = React.useMemo(() => {
    if (findText.trim() === "") return [] as CellRef[];
    const needle = findText.trim().toLowerCase();
    const found: CellRef[] = [];
    for (const row of rows) {
      for (const field of fields) {
        if (show(row.cells[field.column]?.raw ?? row.cells[field.column]?.value).toLowerCase().includes(needle)) {
          found.push({ row: row._row, fieldId: field.id });
        }
      }
    }
    return found;
  }, [rows, sheet, findText]);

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

  const loadSheets = React.useCallback(async (id: string) => {
    const list = await listSheets(id);
    setSheets(list);
    const first = list[0] ?? null;
    setActiveSheet((current) => (current && list.some((s) => s.id === current) ? current : (first?.id ?? null)));
    return list;
  }, []);

  React.useEffect(() => {
    if (selected === null) {
      setSheets([]);
      setActiveSheet(null);
      setRows([]);
      return;
    }
    let live = true;
    void loadSheets(selected).catch((e: unknown) => {
      if (live) setError(String(e));
    });
    return () => {
      live = false;
    };
  }, [selected, loadSheets]);

  const loadRows = React.useCallback(async (id: string, name: string) => {
    // Charts are read with the grid: their definitions point at field ids
    // and rows, and their values are taken from the rows already in state.
    const [list, chartList] = await Promise.all([
      listRows(id, name),
      // An older box has no chart route; the grid still opens without one.
      listCharts(id, name).catch(() => [] as Chart[]),
    ]);
    setRows(list);
    setCharts(chartList);
    setDrafts({});
    setCell(null);
    setAnchor(null);
    setEditing(false);
  }, []);

  React.useEffect(() => {
    if (selected !== null && activeSheet !== null) {
      let live = true;
      void loadRows(selected, activeSheet).catch((e: unknown) => {
        if (live) setError(String(e));
      });
      return () => {
        live = false;
      };
    }
  }, [selected, activeSheet, loadRows, message]);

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

  const push = (label: string, undo: () => Promise<void>, redo: () => Promise<void>) => {
    setHistory((current) => [...current, { label, undo, redo }].slice(-HISTORY_LIMIT));
    setFuture([]);
  };

  const reload = async () => {
    if (selected === null) return;
    await loadSheets(selected);
    if (activeSheet !== null) await loadRows(selected, activeSheet);
  };

  const undo = () => {
    const entry = history[history.length - 1];
    if (entry === undefined || busy) return;
    void act(async () => {
      await entry.undo();
      setHistory((current) => current.slice(0, -1));
      setFuture((current) => [...current, entry]);
      await reload();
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
      await reload();
      setMessage(t("sheets.redo"));
    });
  };

  const historyForValues = (label: string, before: { row: number; field: string; value: unknown }[], after: { row: number; field: string; value: unknown }[]) =>
    push(
      label,
      async () => {
        for (const change of before) await putCell(selected!, activeSheet!, change.row, change.field, change.value);
      },
      async () => {
        for (const change of after) await putCell(selected!, activeSheet!, change.row, change.field, change.value);
      },
    );

  const historyForStyles = (label: string, before: { row: number; field: string; style: CellStyle | null }[], after: { row: number; field: string; style: CellStyle | null }[]) =>
    push(
      label,
      async () => {
        await putStyles(selected!, activeSheet!, before);
      },
      async () => {
        await putStyles(selected!, activeSheet!, after);
      },
    );

  const commitValue = (field: Field, row: number, raw: string) => {
    const key = `${row}:${field.id}`;
    committing.current.add(key);
    setDrafts((current) => {
      const next = { ...current };
      delete next[key];
      return next;
    });
    const source = editingMdx?.field === field.id && editingMdx.row === row ? editingMdx.source : raw;
    const before = show(rows.find((r) => r._row === row)?.cells[field.column]?.raw ?? "");
    return act(async () => {
      let preview = "";
      if (field.kind === "formula" && source.trim() !== "") {
        const table = rows.map((r) => {
          const object: Record<string, unknown> = { _row: r._row };
          for (const f of fields) object[f.column] = r.cells[f.column]?.raw ?? null;
          return object;
        });
        const current = table.find((r) => r._row === row) ?? { _row: row };
        try {
          preview = show(await formulaValue(source.startsWith("=") ? source : `=${source}`, current, table));
        } catch {
          preview = "";
        }
      }
      const value = convert(source, field.kind);
      await putCell(selected!, activeSheet!, row, field.id, value);
      historyForValues(t("sheets.saved"), [{ row, field: field.id, value: convert(before, field.kind) }], [{ row, field: field.id, value }]);
      setEditingMdx(null);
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
    if (extend) setAnchor((current) => current ?? cell ?? ref);
    else setAnchor(ref);
    setCell(ref);
  };

  const focusRef = (ref: CellRef, edit = false) => {
    window.requestAnimationFrame(() => {
      const scope = gridRef.current;
      if (scope === null) return;
      const selector = `[data-cell="${ref.row}:${ref.fieldId}"] ${edit ? "input, textarea" : ""}`.trim();
      const target = scope.querySelector<HTMLElement>(selector) ?? scope.querySelector<HTMLElement>(`[data-cell="${ref.row}:${ref.fieldId}"]`) ?? scope;
      target.focus();
    });
  };

  const move = (dr: number, dc: number, extend = false) => {
    if (active === null || fields.length === 0) return;
    const row = Math.min(Math.max(rowPosition(active.row) + dr, 0), baseRows.length - 1);
    const column = Math.min(Math.max(fields.findIndex((f) => f.id === active.fieldId) + dc, 0), fields.length - 1);
    const next = { row: baseRows[row]?._row ?? active.row, fieldId: fields[column]?.id ?? active.fieldId };
    select(next, extend);
    setEditing(false);
    focusRef(next);
  };

  const beginEdit = (initial?: string) => {
    if (active === null || activeField === null) return;
    if (activeField.kind === "mdx") {
      setEditingMdx({ row: active.row, field: activeField.id, source: activeRaw });
      return;
    }
    const key = `${active.row}:${activeField.id}`;
    if (initial !== undefined) setDrafts((current) => ({ ...current, [key]: initial }));
    setEditing(true);
    focusRef(active, true);
  };

  const cancelEdit = () => {
    if (active !== null) {
      const key = `${active.row}:${active.fieldId}`;
      setDrafts((current) => {
        const next = { ...current };
        delete next[key];
        return next;
      });
    }
    setEditingMdx(null);
    setEditing(false);
    if (active !== null) focusRef(active);
  };

  const onGridKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (editing || editingMdx !== null) return;
    const key = event.key;
    if (key === "ArrowUp" || key === "ArrowDown" || key === "ArrowLeft" || key === "ArrowRight") {
      event.preventDefault();
      move(key === "ArrowUp" ? -1 : key === "ArrowDown" ? 1 : 0, key === "ArrowLeft" ? -1 : key === "ArrowRight" ? 1 : 0, event.shiftKey);
    } else if (key === "Enter" || key === "F2") {
      event.preventDefault();
      beginEdit();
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
      void clearSelection();
    } else if (key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
      event.preventDefault();
      beginEdit(key);
    }
  };

  const selectedMatrix = () => {
    const values: string[][] = [];
    const styles: (CellStyle | null)[][] = [];
    for (const row of rangeRows) {
      const line: string[] = [];
      const styleLine: (CellStyle | null)[] = [];
      for (const field of rangeFields) {
        const data = row.cells[field.column];
        line.push(show(data?.raw ?? data?.value ?? ""));
        styleLine.push(data?.style ?? null);
      }
      values.push(line);
      styles.push(styleLine);
    }
    return { values, styles };
  };

  const writeMatrix = async (target: CellRef[], values: string[][], styles: (CellStyle | null)[][], label: string) => {
    if (target.length === 0 || selected === null || activeSheet === null) return;
    const beforeValues = target.map((ref) => {
      const field = fields.find((f) => f.id === ref.fieldId)!;
      const row = allRows.find((r) => r._row === ref.row);
      return { row: ref.row, field: ref.fieldId, value: row?.cells[field.column]?.raw ?? null };
    });
    const beforeStyles = target.map((ref) => {
      const field = fields.find((f) => f.id === ref.fieldId)!;
      const row = allRows.find((r) => r._row === ref.row);
      return { row: ref.row, field: ref.fieldId, style: row?.cells[field.column]?.style ?? null };
    });
    await act(async () => {
      for (let index = 0; index < target.length && index < MAX_PASTE; index++) {
        const ref = target[index]!;
        const field = fields.find((f) => f.id === ref.fieldId);
        if (field === undefined) continue;
        await putCell(selected, activeSheet, ref.row, ref.fieldId, convert(values[index]?.[0] ?? "", field.kind));
      }
      const styleChanges = target.slice(0, MAX_PASTE).map((ref, index) => ({ row: ref.row, field: ref.fieldId, style: styles[index]?.[0] ?? null }));
      try {
        await putStyles(selected, activeSheet, styleChanges);
      } catch {
        // An older box may not have the style table; values still landed.
      }
      const afterValues = target.map((ref, index) => ({ row: ref.row, field: ref.fieldId, value: convert(values[index]?.[0] ?? "", fields.find((f) => f.id === ref.fieldId)?.kind ?? "text") }));
      push(label, async () => {
        for (const change of beforeValues) await putCell(selected, activeSheet, change.row, change.field, change.value);
        await putStyles(selected, activeSheet, beforeStyles);
      }, async () => {
        for (const change of afterValues) await putCell(selected, activeSheet, change.row, change.field, change.value);
        await putStyles(selected, activeSheet, styleChanges);
      });
      await loadRows(selected, activeSheet);
    });
  };

  const clearSelection = async () => {
    const matrix = selectedMatrix();
    const target: CellRef[] = [];
    for (const row of rangeRows) for (const field of rangeFields) target.push({ row: row._row, fieldId: field.id });
    await writeMatrix(target, matrix.values.map(() => [""]), matrix.styles.map(() => [null]), t("sheets.delete"));
  };

  const copySelection = (): boolean => {
    const matrix = selectedMatrix();
    if (matrix.values.length === 0) return false;
    clipboard.current = { ...matrix, height: matrix.values.length, width: matrix.values[0]?.length ?? 1 };
    const text = matrix.values.map((line) => line.join("\t")).join("\n");
    return text !== "";
  };

  const pasteText = (text: string) => {
    if (active === null || selected === null || activeSheet === null) return;
    const lines = text.replace(/\r/g, "").split("\n").filter((line, index, all) => line !== "" || index !== all.length - 1);
    if (lines.length === 0) return;
    const startRow = rowPosition(active.row);
    const startCol = fields.findIndex((f) => f.id === active.fieldId);
    const parsed = lines.map((line) => line.split("\t"));
    const target: CellRef[] = [];
    const values: string[][] = [];
    const styles: (CellStyle | null)[][] = [];
    for (let r = 0; r < parsed.length && r + startRow < baseRows.length && target.length < MAX_PASTE; r++) {
      for (let c = 0; c < parsed[r]!.length && c + startCol < fields.length && target.length < MAX_PASTE; c++) {
        target.push({ row: baseRows[r + startRow]!._row, fieldId: fields[c + startCol]!.id });
        values.push([parsed[r]![c]!]);
        const internal = clipboard.current;
        styles.push([internal !== null && internal !== undefined ? (internal.styles[r % internal.height]?.[c % internal.width] ?? null) : null]);
      }
    }
    void writeMatrix(target, values, styles, t("sheets.paste"));
  };

  const applyStyle = (patch: CellStyle) => {
    if (selected === null || activeSheet === null || rangeRows.length === 0) return;
    const after: { row: number; field: string; style: CellStyle | null }[] = [];
    const before: { row: number; field: string; style: CellStyle | null }[] = [];
    for (const row of rangeRows) {
      for (const field of rangeFields) {
        const previous = row.cells[field.column]?.style ?? null;
        before.push({ row: row._row, field: field.id, style: previous });
        after.push({ row: row._row, field: field.id, style: { ...previous, ...patch } });
      }
    }
    void act(async () => {
      await putStyles(selected, activeSheet, after);
      historyForStyles(t("sheets.menu.format"), before, after);
      // Keep the new style in local state: a second control changed in the
      // same breath must merge into the first, not into a stale fetch.
      setRows((current) =>
        current.map((row) => {
          const changes = after.filter((change) => change.row === row._row);
          if (changes.length === 0) return row;
          const cells = { ...row.cells };
          for (const change of changes) {
            const field = fields.find((f) => f.id === change.field);
            if (field === undefined) continue;
            const existing = cells[field.column] ?? { raw: null, value: null };
            cells[field.column] = { ...existing, style: change.style ?? undefined };
          }
          return { ...row, cells };
        }),
      );
    });
  };

  /* Row insert/delete is a service write: generated table identifiers, one
   * bound row number, and styles/MDX coordinates move with the row. Undo is
   * offered for insert only, where it cannot destroy data. */
  const shiftRowNow = (row: number, direction: "insert" | "delete") => {
    if (selected === null || activeSheet === null) return;
    void act(async () => {
      await shiftRow(selected, activeSheet, row, direction);
      if (direction === "insert") {
        push(t("sheets.insertRowAbove"), async () => {
          await shiftRow(selected, activeSheet, row, "delete");
          await loadRows(selected, activeSheet);
        }, async () => {
          await shiftRow(selected, activeSheet, row, "insert");
          await loadRows(selected, activeSheet);
        });
      }
      setCell(null);
      setAnchor(null);
      await loadRows(selected, activeSheet);
    });
  };

  const mergeSelection = () => {
    if (selected === null || activeSheet === null) return;
    const first = rangeRows[0];
    const field = rangeFields[0];
    if (first === undefined || field === undefined || rangeRows.length * rangeFields.length < 2 || active?.row !== first._row || active.fieldId !== field.id) {
      setError(t("sheets.mergeAnchor"));
      return;
    }
    const row = first._row;
    const fieldId = field.id;
    const rowspan = rangeRows.length;
    const colspan = rangeFields.length;
    void act(async () => {
      await setMerge(selected, activeSheet, row, fieldId, rowspan, colspan);
      push(t("sheets.mergeCells"), async () => {
        await clearMerge(selected, activeSheet, row, fieldId);
        await loadRows(selected, activeSheet);
      }, async () => {
        await setMerge(selected, activeSheet, row, fieldId, rowspan, colspan);
        await loadRows(selected, activeSheet);
      });
      await loadRows(selected, activeSheet);
    });
  };

  const unmergeNow = (row: number, field: string) => {
    if (selected === null || activeSheet === null) return;
    void act(async () => {
      await clearMerge(selected, activeSheet, row, field);
      await loadRows(selected, activeSheet);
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
    const numeric = range.fields.some((id) => {
      const kind = fields.find((f) => f.id === id)?.kind;
      return kind === "number" || kind === "formula";
    });
    if (!numeric) {
      setError(t("sheets.chartNoNumeric"));
      return;
    }
    const book = selected;
    const name = activeSheet;
    void act(async () => {
      const created = await putChart(book, name, { type: chartType, title: chartTitle, range });
      setCharts((current) => [...current, created]);
      push(t("sheets.chartInsert"), async () => {
        await deleteChart(book, name, created.id);
        setCharts((current) => current.filter((item) => item.id !== created.id));
      }, async () => {
        await putChart(book, name, created);
        setCharts((current) => [...current.filter((item) => item.id !== created.id), created]);
      });
      setChartOpen(false);
      setMessage(t("sheets.chartCreated"));
    });
  };

  const removeChartNow = (chart: Chart) => {
    if (selected === null || activeSheet === null) return;
    const book = selected;
    const name = activeSheet;
    void act(async () => {
      await deleteChart(book, name, chart.id);
      setCharts((current) => current.filter((item) => item.id !== chart.id));
      push(t("sheets.chartRemoved"), async () => {
        await putChart(book, name, chart);
        setCharts((current) => [...current.filter((item) => item.id !== chart.id), chart]);
      }, async () => {
        await deleteChart(book, name, chart.id);
        setCharts((current) => current.filter((item) => item.id !== chart.id));
      });
      setMessage(t("sheets.chartRemoved"));
    });
  };

  /* The fill handle copies the active cell's value and style over every cell
   * dragged through, committed once on mouse-up through the same API calls
   * as paste. An older box without the style table still gets the values. */
  const flushFill = () => {
    const source = fillSource.current;
    const targets = fillTargets.current;
    filling.current = false;
    fillSource.current = null;
    fillTargets.current = [];
    if (source === null || targets.length === 0 || selected === null || activeSheet === null) return;
    const field = fields.find((f) => f.id === source.fieldId);
    // baseRows includes the blank rows the grid shows: a fill can create one.
    const sourceRow = baseRows.find((r) => r._row === source.row);
    if (field === undefined || sourceRow === undefined) return;
    const value = sourceRow.cells[field.column]?.raw ?? null;
    const style = sourceRow.cells[field.column]?.style ?? null;
    const before = targets.flatMap((ref) => {
      const targetField = fields.find((f) => f.id === ref.fieldId);
      const targetRow = baseRows.find((r) => r._row === ref.row);
      return targetField !== undefined && targetRow !== undefined
        ? [{ row: ref.row, field: ref.fieldId, value: targetRow.cells[targetField.column]?.raw ?? null, style: targetRow.cells[targetField.column]?.style ?? null }]
        : [];
    });
    const after = before.map((change) => ({ ...change, value, style }));
    void act(async () => {
      for (const change of after) await putCell(selected, activeSheet, change.row, change.field, change.value);
      try {
        await putStyles(selected, activeSheet, after.map((change) => ({ row: change.row, field: change.field, style: change.style })));
      } catch {
        // Values still landed on a box without the style table.
      }
      push(t("sheets.fillHint"), async () => {
        for (const change of before) await putCell(selected, activeSheet, change.row, change.field, change.value);
        await putStyles(selected, activeSheet, before.map((change) => ({ row: change.row, field: change.field, style: change.style })));
      }, async () => {
        for (const change of after) await putCell(selected, activeSheet, change.row, change.field, change.value);
        await putStyles(selected, activeSheet, after.map((change) => ({ row: change.row, field: change.field, style: change.style })));
      });
      await loadRows(selected, activeSheet);
    });
  };
  const flushFillRef = React.useRef<() => void>(() => undefined);
  flushFillRef.current = flushFill;

  const sortActive = (direction: "asc" | "desc") => {
    if (activeField === null || selected === null || activeSheet === null) return;
    if (activeField.kind === "formula" || activeField.kind === "mdx") return;
    const field = activeField;
    const source = rangeRows.map((row) => ({
      row: row._row,
      raw: show(row.cells[field.column]?.raw ?? row.cells[field.column]?.value ?? ""),
      style: row.cells[field.column]?.style ?? null,
    }));
    const sorted = [...source].sort((a, b) => {
      const an = Number(a.raw);
      const bn = Number(b.raw);
      const numeric = field.kind === "number" && a.raw.trim() !== "" && b.raw.trim() !== "" && Number.isFinite(an) && Number.isFinite(bn);
      const comparison = numeric ? an - bn : a.raw.localeCompare(b.raw, undefined, { numeric: true });
      return direction === "asc" ? comparison : -comparison;
    });
    const before = source.map((entry) => ({ row: entry.row, field: field.id, value: convert(entry.raw, field.kind), style: entry.style }));
    const after = sorted.map((entry, index) => ({ row: source[index]!.row, field: field.id, value: convert(entry.raw, field.kind), style: entry.style }));
    void act(async () => {
      for (const change of after) await putCell(selected, activeSheet, change.row, change.field, change.value);
      await putStyles(selected, activeSheet, after.map((change) => ({ row: change.row, field: change.field, style: change.style })));
      push(t(direction === "asc" ? "sheets.sortAsc" : "sheets.sortDesc"), async () => {
        for (const change of before) await putCell(selected, activeSheet, change.row, change.field, change.value);
        await putStyles(selected, activeSheet, before.map((change) => ({ row: change.row, field: change.field, style: change.style })));
      }, async () => {
        for (const change of after) await putCell(selected, activeSheet, change.row, change.field, change.value);
        await putStyles(selected, activeSheet, after.map((change) => ({ row: change.row, field: change.field, style: change.style })));
      });
      await loadRows(selected, activeSheet);
    });
  };

  const replaceAll = () => {
    if (findText.trim() === "" || selected === null || activeSheet === null) return;
    const targets = matches.filter((ref) => fields.find((f) => f.id === ref.fieldId)?.kind !== "formula");
    const before = targets.map((ref) => {
      const field = fields.find((f) => f.id === ref.fieldId)!;
      const row = rows.find((r) => r._row === ref.row)!;
      return { row: ref.row, field: ref.fieldId, value: row.cells[field.column]?.raw ?? null };
    });
    const after = before.map((change) => ({ ...change, value: convert(show(change.value).replaceAll(findText.trim(), replaceText), fields.find((f) => f.id === change.field)!.kind) }));
    void act(async () => {
      for (const change of after) await putCell(selected, activeSheet, change.row, change.field, change.value);
      historyForValues(t("sheets.replaceAll"), before, after);
      await loadRows(selected, activeSheet);
      setFindOpen(false);
    });
  };

  const addSheetNow = () => {
    if (selected === null) return;
    const name = `Sheet ${sheets.length + 1}`;
    void act(async () => {
      const created = await addSheet(selected, name);
      await loadSheets(selected);
      setActiveSheet(created.id);
      push(t("sheets.addSheet"), async () => {
        await removeSheet(selected, created.id);
        await loadSheets(selected);
      }, async () => {
        await addSheet(selected, name);
        await loadSheets(selected);
      });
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
      await loadSheets(selected);
      push(t("sheets.addField"), async () => {
        await removeField(selected, sheet.id, created.id);
        await loadSheets(selected);
      }, async () => {
        await addField(selected, sheet.id, name, kind);
        await loadSheets(selected);
      });
    });
  };

  const doRename = () => {
    if (rename === null || selected === null || activeSheet === null || rename.value.trim() === "") return;
    const { kind, id, value } = rename;
    const previous = kind === "sheet" ? (sheets.find((s) => s.id === id)?.name ?? "") : (fields.find((f) => f.id === id)?.name ?? "");
    void act(async () => {
      if (kind === "sheet") await updateSheet(selected, id, { name: value });
      else await updateField(selected, activeSheet, id, value);
      setRename(null);
      await loadSheets(selected);
      push(kind === "sheet" ? t("sheets.renameSheet") : t("sheets.renameColumn"), async () => {
        if (kind === "sheet") await updateSheet(selected, id, { name: previous });
        else await updateField(selected, activeSheet, id, previous);
        await loadSheets(selected);
      }, async () => {
        if (kind === "sheet") await updateSheet(selected, id, { name: value });
        else await updateField(selected, activeSheet, id, value);
        await loadSheets(selected);
      });
    });
  };

  const doDelete = () => {
    if (confirm === null || selected === null || activeSheet === null) return;
    const { kind, id } = confirm;
    void act(async () => {
      if (kind === "sheet") {
        await removeSheet(selected, id);
        setActiveSheet(null);
      } else if (kind === "rows") {
        await shiftRowNow(Number(id), "delete");
      } else if (kind === "unmerge") {
        const anchor = active;
        const rowspan = activeCellData?.merge?.rowspan ?? 1;
        const colspan = activeCellData?.merge?.colspan ?? 1;
        unmergeNow(Number(id), (anchor?.fieldId ?? ""));
        if (anchor !== null && selected !== null && activeSheet !== null) {
          push(t("sheets.unmergeCells"), async () => {
            await setMerge(selected, activeSheet, anchor.row, anchor.fieldId, rowspan, colspan);
            await loadRows(selected, activeSheet);
          }, async () => {
            await clearMerge(selected, activeSheet, anchor.row, anchor.fieldId);
            await loadRows(selected, activeSheet);
          });
        }
      } else {
        await removeField(selected, activeSheet, id);
        setCell(null);
        setAnchor(null);
      }
      setConfirm(null);
      await loadSheets(selected);
    });
  };

  const toggleFreeze = (axis: "row" | "column") => {
    if (sheet === null || selected === null || activeSheet === null) return;
    const current = axis === "row" ? sheet.frozenRow === true : sheet.frozenColumn === true;
    void act(async () => {
      await updateSheet(selected, activeSheet, axis === "row" ? { frozenRow: !current } : { frozenColumn: !current });
      await loadSheets(selected);
    });
  };

  React.useEffect(() => {
    const onMouseUp = () => {
      dragging.current = false;
      flushFillRef.current();
    };
    // A table cell's input can swallow mouseenter; tracking the element
    // under the pointer makes the fill handle work across the whole grid.
    const onMove = (event: MouseEvent) => {
      if (!filling.current) return;
      const element = (event.target as HTMLElement | null)?.closest<HTMLElement>("[data-cell]");
      const key = element?.dataset["cell"];
      if (key === undefined) return;
      const [row, fieldId] = key.split(":");
      if (row === undefined || fieldId === undefined) return;
      const target = { row: Number(row), fieldId };
      if (!fillTargets.current.some((item) => item.row === target.row && item.fieldId === target.fieldId)) {
        fillTargets.current.push(target);
      }
      setCell(target);
    };
    window.addEventListener("mouseup", onMouseUp);
    window.addEventListener("mousemove", onMove);
    return () => {
      window.removeEventListener("mouseup", onMouseUp);
      window.removeEventListener("mousemove", onMove);
    };
  }, []);

  React.useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      shiftRef.current = event.shiftKey;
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
    const onKeyUp = (event: KeyboardEvent) => {
      shiftRef.current = event.shiftKey;
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("keyup", onKeyUp);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", onKeyUp);
    };
  });

  const menuItems = (items: MenuItem[]) => (
    <>
      {items.map((item, index) =>
        item.separator === true ? (
          <DropdownMenuSeparator key={index} />
        ) : (
          <DropdownMenuItem key={index} disabled={item.disabled} onSelect={item.onSelect} aria-keyshortcuts={item.keys}>
            {item.checked !== undefined && <span aria-hidden="true" className="w-3 text-accent">{item.checked ? "✓" : ""}</span>}
            {item.label}
          </DropdownMenuItem>
        ),
      )}
    </>
  );

  const menu = [
    {
      key: "file",
      label: t("sheets.menu.file"),
      items: [
        { label: t("sheets.new"), onSelect: () => setNewBook(true) },
        ...(workbooks ?? []).map((book) => ({ label: book.name, onSelect: () => setSelected(book.id) })),
        { separator: true },
        { label: t("sheets.importExcel"), onSelect: () => excelInput.current?.click() },
        { label: t("sheets.importFile"), onSelect: () => sheetsInput.current?.click() },
        { label: t("sheets.export"), disabled: selected === null, onSelect: () => exportLink.current?.click() },
        { label: t("sheets.exportCsv"), disabled: selected === null || activeSheet === null, onSelect: () => csvLink.current?.click() },
      ] as MenuItem[],
    },
    {
      key: "edit",
      label: t("sheets.menu.edit"),
      items: [
        { label: t("sheets.undo"), disabled: history.length === 0 || busy, onSelect: undo, keys: "Control+Z" },
        { label: t("sheets.redo"), disabled: future.length === 0 || busy, onSelect: redo, keys: "Control+Y" },
        { separator: true },
        { label: t("sheets.cut"), onSelect: () => { if (copySelection()) void clearSelection(); } },
        { label: t("sheets.copy"), onSelect: () => copySelection() },
        { label: t("sheets.paste"), onSelect: () => void navigator.clipboard?.readText().then(pasteText).catch(() => undefined) },
        { separator: true },
        { label: t("sheets.findReplace"), onSelect: () => setFindOpen(true), keys: "Control+F" },
        { separator: true },
        { label: t("sheets.deleteRow"), disabled: sheet === null || active === null, onSelect: () => setConfirm({ kind: "rows", id: String(active?.row ?? 1), name: String(active?.row ?? 1) }) },
        ...(activeField?.kind === "mdx" ? [{ label: t("sheets.editMdx"), onSelect: () => beginEdit() }] : []),
      ] as MenuItem[],
    },
    {
      key: "view",
      label: t("sheets.view"),
      items: [
        { label: t("sheets.freezeRow"), checked: sheet?.frozenRow === true, disabled: sheet === null, onSelect: () => toggleFreeze("row") },
        { label: t("sheets.freezeColumn"), checked: sheet?.frozenColumn === true, disabled: sheet === null, onSelect: () => toggleFreeze("column") },
      ] as MenuItem[],
    },
    {
      key: "insert",
      label: t("sheets.menu.insert"),
      items: [
        { label: t("sheets.addSheet"), disabled: selected === null, onSelect: addSheetNow },
        { label: t("sheets.addField"), disabled: sheet === null, onSelect: addColumnNow },
        { label: t("sheets.chartInsert"), disabled: sheet === null || selectionLabel === "", onSelect: openChartDialog },
        { separator: true },
        { label: t("sheets.insertRowAbove"), disabled: sheet === null || active === null, onSelect: () => shiftRowNow(active?.row ?? 1, "insert") },
        { label: t("sheets.insertRowBelow"), disabled: sheet === null || active === null, onSelect: () => shiftRowNow((active?.row ?? 1) + 1, "insert") },
      ] as MenuItem[],
    },
    {
      key: "format",
      label: t("sheets.menu.format"),
      items: [
        { label: t("sheets.bold"), checked: activeStyle.bold === true, onSelect: () => applyStyle({ bold: activeStyle.bold !== true }) },
        { label: t("sheets.italic"), checked: activeStyle.italic === true, onSelect: () => applyStyle({ italic: activeStyle.italic !== true }) },
        { label: t("sheets.underline"), checked: activeStyle.underline === true, onSelect: () => applyStyle({ underline: activeStyle.underline !== true }) },
        { separator: true },
        { label: t("sheets.font"), disabled: true },
        ...FONT_FAMILIES.map((family) => ({
          label: t(FONT_FAMILY_KEYS[family]),
          checked: (activeStyle.fontFamily ?? "sans") === family,
          onSelect: () => applyStyle({ fontFamily: family }),
        })),
        { separator: true },
        { label: t("sheets.fontSize"), disabled: true },
        ...FONT_SIZES.map((size) => ({
          label: String(size),
          checked: (activeStyle.fontSize ?? 12) === size,
          onSelect: () => applyStyle({ fontSize: size }),
        })),
        { separator: true },
        ...PALETTE.filter((p) => p.value !== "").flatMap((p) => [
          { label: `${t("sheets.textColor")} · ${t(p.label)}`, onSelect: () => applyStyle({ color: p.value }) },
          { label: `${t("sheets.fillColor")} · ${t(p.label)}`, onSelect: () => applyStyle({ fill: p.value }) },
        ]),
        { separator: true },
        ...(["left", "center", "right"] as Alignment[]).map((align) => ({
          label: t(align === "left" ? "sheets.alignLeft" : align === "center" ? "sheets.alignCenter" : "sheets.alignRight"),
          checked: (activeStyle.align ?? "left") === align,
          onSelect: () => applyStyle({ align }),
        })),
        { separator: true },
        { label: t("sheets.numberFormat"), disabled: true },
        ...NUMBER_FORMATS.map((format) => ({
          label: t(NUMBER_FORMAT_KEYS[format]),
          checked: (activeStyle.numberFormat ?? "auto") === format,
          onSelect: () => applyStyle({ numberFormat: format }),
        })),
        { separator: true },
        { label: t("sheets.mergeCells"), disabled: sheet === null || active === null, onSelect: mergeSelection },
        {
          label: t("sheets.unmergeCells"),
          disabled: activeCellData?.merge?.rowspan === undefined,
          onSelect: () => setConfirm({ kind: "unmerge", id: String(active?.row ?? 1), name: t("sheets.unmergeCells") }),
        },
      ] as MenuItem[],
    },
    {
      key: "data",
      label: t("sheets.menu.data"),
      items: [
        { label: t("sheets.sortAsc"), disabled: activeField === null || activeField.kind === "formula" || activeField.kind === "mdx", onSelect: () => sortActive("asc") },
        { label: t("sheets.sortDesc"), disabled: activeField === null || activeField.kind === "formula" || activeField.kind === "mdx", onSelect: () => sortActive("desc") },
        { separator: true },
        { label: t("sheets.filter"), disabled: sheet === null, onSelect: () => columnInput.current?.blur() },
        { label: t("sheets.showAll"), disabled: filter === "", onSelect: () => setFilter("") },
      ] as MenuItem[],
    },
    {
      key: "help",
      label: t("sheets.menu.help"),
      items: [{ label: t("sheets.help"), onSelect: () => window.open(`${HANDBOOK_BASE}manual/sheets/`, "_blank", "noopener") }] as MenuItem[],
    },
  ];

  const icon = (
    key: string,
    label: string,
    image: IconSvgElement,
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
        <HugeiconsIcon icon={image} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </TooltipTrigger>
      <TooltipContent side="bottom">
        {label}
        {keys !== undefined && <span className="ml-2 text-faint">{keys.replaceAll("+", " + ")}</span>}
      </TooltipContent>
    </Tooltip>
  );

  const rule = <span aria-hidden="true" className="mx-1.5 h-5 w-px shrink-0 bg-line" />;
  const group = (label: string, content: React.ReactNode) => (
    <div role="group" aria-label={label} className="flex items-center gap-0.5">
      <span aria-hidden="true" className="mr-1 text-[10px] font-semibold uppercase tracking-wider text-faint">{label}</span>
      {content}
    </div>
  );

  return (
    <div aria-busy={busy}>
      <PaneHeader title={t("sheets.title")} summary={t("sheets.summary")} />
      <div className="flex h-[min(78dvh,820px)] min-h-[560px] flex-col overflow-hidden rounded-card border border-line bg-surface shadow-card">
        {/* Menu bar: every entry is a command the app can actually run. */}
        <div role="menubar" aria-label={t("sheets.menuBar")} className="flex shrink-0 items-center gap-0.5 border-b border-hair bg-surface px-2 py-1 sm:px-3" data-testid="sheets-menubar">
          {menu.map((entry) => (
            <DropdownMenu key={entry.key}>
              <DropdownMenuTrigger
                render={<Button role="menuitem" variant="ghost" size="sm" className="h-7 px-2 text-[12px]" onMouseDown={(e) => e.preventDefault()} />}
              >
                {entry.label}
              </DropdownMenuTrigger>
              <DropdownMenuContent align="start" className="max-h-[70dvh] overflow-y-auto">
                {menuItems(entry.items)}
              </DropdownMenuContent>
            </DropdownMenu>
          ))}
          <span className="ml-auto truncate px-2 text-[11px] text-faint">{workbook?.name ?? ""}</span>
        </div>

        {/* Ribbon: Office-style tabs over grouped ghost controls. The tab
         * strip keeps the same tokens as the Docs/Slides ribbon; every tab
         * reveals a distinct set of commands, nothing is duplicated. */}
        <div className="shrink-0 border-b border-hair bg-surface">
          <div className="flex items-end gap-1 border-b border-hair px-2 pt-1.5 sm:px-3" role="tablist" aria-label={t("office.toolbar")}>
            {(["home", "insert", "format", "view"] as const).map((tab) => (
              <button
                key={tab}
                type="button"
                role="tab"
                aria-selected={ribbonTab === tab}
                className={cn(
                  "h-8 rounded-t-control px-3 text-[12px] font-medium transition-colors",
                  ribbonTab === tab ? "border-b-2 border-accent bg-accent-wash text-accent" : "text-muted hover:bg-sunk hover:text-ink",
                )}
                onClick={() => setRibbonTab(tab)}
              >
                {t(`sheets.ribbon.${tab}`)}
              </button>
            ))}
            <span className="ml-auto truncate px-2 pb-1 text-[11px] text-faint">{workbook?.name ?? ""}</span>
          </div>
          <div
            role="toolbar"
            aria-label={t("office.toolbar")}
            className="flex min-h-14 shrink-0 flex-wrap items-center gap-x-2 gap-y-1.5 bg-surface px-2 py-2 sm:px-3"
            data-testid="sheets-toolbar"
          >
            {ribbonTab === "home" && (
              <>
                {group(t("sheets.group.workbook"), (
                  <>
                    <DropdownMenu>
                      <DropdownMenuTrigger
                        render={<Button variant="ghost" size="sm" className="max-w-44 gap-1.5 font-medium" data-testid="sheets-workbook" onMouseDown={(e) => e.preventDefault()} />}
                      >
                        <HugeiconsIcon icon={FileSpreadsheetIcon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                        <span className="truncate">{workbook?.name ?? t("sheets.new")}</span>
                        <HugeiconsIcon icon={ArrowDown01Icon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                      </DropdownMenuTrigger>
                      <DropdownMenuContent align="start">
                        <DropdownMenuLabel>{t("sheets.open")}</DropdownMenuLabel>
                        {(workbooks ?? []).map((book) => (
                          <DropdownMenuItem key={book.id} onSelect={() => setSelected(book.id)}>{book.name}</DropdownMenuItem>
                        ))}
                        <DropdownMenuSeparator />
                        <DropdownMenuItem onSelect={() => setNewBook(true)}>{t("sheets.new")}</DropdownMenuItem>
                      </DropdownMenuContent>
                    </DropdownMenu>
                    {icon("new", t("sheets.new"), FileAddIcon, () => setNewBook(true), false)}
                    {icon("import-excel", t("sheets.importExcel"), Upload01Icon, () => excelInput.current?.click(), false)}
                    {icon("import-sheets", t("sheets.importFile"), FileInputIcon, () => sheetsInput.current?.click(), false)}
                    {icon("export", t("sheets.export"), Download02Icon, () => exportLink.current?.click(), selected === null)}
                    {icon("export-csv", t("sheets.exportCsv"), Table01Icon, () => csvLink.current?.click(), selected === null || activeSheet === null)}
                  </>
                ))}
                {rule}
                {group(t("sheets.group.edit"), (
                  <>
                    {icon("undo", t("sheets.undo"), UndoIcon, undo, history.length === 0 || busy, undefined, "Control+Z")}
                    {icon("redo", t("sheets.redo"), RedoIcon, redo, future.length === 0 || busy, undefined, "Control+Y")}
                    {icon("cut", t("sheets.cut"), ScissorsIcon, () => { if (copySelection()) void clearSelection(); })}
                    {icon("copy", t("sheets.copy"), Copy01Icon, () => copySelection())}
                    {icon("paste", t("sheets.paste"), ClipboardIcon, () => void navigator.clipboard?.readText().then(pasteText).catch(() => undefined))}
                    {icon("find", t("sheets.findReplace"), Search01Icon, () => setFindOpen(true), false, undefined, "Control+F")}
                    {icon("delete-row", t("sheets.deleteRow"), Cancel01Icon, () => setConfirm({ kind: "rows", id: String(active?.row ?? 1), name: String(active?.row ?? 1) }), sheet === null || active === null)}
                    {icon("sort-asc", t("sheets.sortAsc"), ArrowUpDownIcon, () => sortActive("asc"), activeField === null || activeField.kind === "formula" || activeField.kind === "mdx")}
                    {icon("sort-desc", t("sheets.sortDesc"), ArrowDown01Icon, () => sortActive("desc"), activeField === null || activeField.kind === "formula" || activeField.kind === "mdx")}
                  </>
                ))}
              </>
            )}
            {ribbonTab === "insert" && (
              <>
                {group(t("sheets.group.insert"), (
                  <>
                    {icon("add-sheet", t("sheets.addSheet"), Add01Icon, addSheetNow, selected === null)}
                    {icon("add-column", t("sheets.addField"), Table01Icon, addColumnNow, sheet === null)}
                    {icon("chart", t("sheets.chartInsert"), PresentationBarChart01Icon, openChartDialog, sheet === null || selectionLabel === "")}
                    {icon("insert-row-above", t("sheets.insertRowAbove"), Add01Icon, () => shiftRowNow(active?.row ?? 1, "insert"), sheet === null || active === null)}
                    {icon("insert-row-below", t("sheets.insertRowBelow"), ArrowDown01Icon, () => shiftRowNow((active?.row ?? 1) + 1, "insert"), sheet === null || active === null)}
                  </>
                ))}
              </>
            )}
            {ribbonTab === "format" && (
              <>
                {group(t("sheets.menu.format"), (
                  <>
                    {icon("bold", t("sheets.bold"), TextBoldIcon, () => applyStyle({ bold: activeStyle.bold !== true }), sheet === null, activeStyle.bold === true)}
                    {icon("italic", t("sheets.italic"), TextItalicIcon, () => applyStyle({ italic: activeStyle.italic !== true }), sheet === null, activeStyle.italic === true)}
                    {icon("underline", t("sheets.underline"), TextUnderlineIcon, () => applyStyle({ underline: activeStyle.underline !== true }), sheet === null, activeStyle.underline === true)}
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
                        <NativeSelectOption key={family} value={family}>{t(FONT_FAMILY_KEYS[family])}</NativeSelectOption>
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
                        align === "left" ? TextAlignLeftIcon : align === "center" ? TextAlignCenterIcon : TextAlignRightIcon,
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
                        <NativeSelectOption key={format} value={format}>{t(NUMBER_FORMAT_KEYS[format])}</NativeSelectOption>
                      ))}
                    </NativeSelect>
                    <DropdownMenu>
                      <DropdownMenuTrigger
                        render={<Button variant="ghost" size="sm" aria-label={t("sheets.textColor")} onMouseDown={(e) => e.preventDefault()} />}
                      >
                        <HugeiconsIcon icon={MoreVerticalIcon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                        {t("sheets.textColor")}
                      </DropdownMenuTrigger>
                      <DropdownMenuContent align="start">
                        {PALETTE.map((paint) => (
                          <DropdownMenuItem key={paint.value || "auto"} onSelect={() => applyStyle({ color: paint.value })}>{t(paint.label)}</DropdownMenuItem>
                        ))}
                        <DropdownMenuSeparator />
                        <DropdownMenuLabel>{t("sheets.fillColor")}</DropdownMenuLabel>
                        {PALETTE.map((paint) => (
                          <DropdownMenuItem key={paint.value || "auto"} onSelect={() => applyStyle({ fill: paint.value })}>{t(paint.label)}</DropdownMenuItem>
                        ))}
                      </DropdownMenuContent>
                    </DropdownMenu>
                    {icon("merge-cells", t("sheets.mergeCells"), Add01Icon, mergeSelection, sheet === null || active === null)}
                    {icon("unmerge-cells", t("sheets.unmergeCells"), Cancel01Icon, () => setConfirm({ kind: "unmerge", id: String(active?.row ?? 1), name: t("sheets.unmergeCells") }), activeCellData?.merge?.rowspan === undefined)}
                  </>
                ))}
              </>
            )}
            {ribbonTab === "view" && (
              <>
                {group(t("sheets.group.view"), (
                  <>
                    {icon("freeze-row", t("sheets.freezeRow"), ArrowUpDownIcon, () => toggleFreeze("row"), sheet === null, sheet?.frozenRow === true)}
                    {icon("freeze-column", t("sheets.freezeColumn"), TextAlignLeftIcon, () => toggleFreeze("column"), sheet === null, sheet?.frozenColumn === true)}
                  </>
                ))}
              </>
            )}
          </div>
        </div>

        <div className="flex h-9 shrink-0 items-stretch border-b border-hair bg-surface">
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
                    const match = /^([A-Za-z]+)(\d+)$/.exec((nameDraft ?? "").trim());
                    if (match !== null) {
                      const field = fields[columnIndex(match[1]!)];
                      const row = baseRows.find((r) => r._row === Number(match[2]));
                      if (field !== undefined && row !== undefined) {
                        select({ row: row._row, fieldId: field.id });
                        focusRef({ row: row._row, fieldId: field.id });
                      }
                    }
                    setNameDraft(null);
                  }
                }}
              />
              <span aria-hidden="true" className="flex w-9 shrink-0 items-center justify-center font-serif text-[15px] italic text-accent">fx</span>
              <input
                className="min-w-0 flex-1 bg-transparent px-1 text-[13px] outline-none placeholder:text-faint"
                aria-label={t("sheets.formula")}
                placeholder={t("sheets.formula")}
                value={formulaText}
                disabled={activeField === null}
                onChange={(e) => {
                  const value = e.target.value;
                  setDrafts({ ...drafts, [activeKey]: value });
                  if (activeField?.kind === "mdx" && active !== null && editingMdx?.field === activeField.id && editingMdx.row === active.row) {
                    setEditingMdx({ ...editingMdx, source: value });
                  }
                }}
                onBlur={() => {
                  if (activeField === null || active === null) return;
                  const draft = drafts[activeKey];
                  if (draft !== undefined && draft !== activeRaw && !committing.current.has(activeKey)) void commitValue(activeField, active.row, draft);
                }}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    e.currentTarget.blur();
                  } else if (e.key === "Escape") {
                    e.preventDefault();
                    setDrafts((current) => {
                      const next = { ...current };
                      delete next[activeKey];
                      return next;
                    });
                    e.currentTarget.blur();
                  }
                }}
              />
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

            <div
              ref={gridRef}
              className="min-h-0 flex-1 overflow-auto bg-surface outline-none"
              data-testid="sheets-grid"
              tabIndex={0}
              onKeyDown={onGridKeyDown}
              onCopy={(e) => {
                if (copySelection()) {
                  e.clipboardData.setData("text/plain", selectedMatrix().values.map((line) => line.join("\t")).join("\n"));
                  e.preventDefault();
                }
              }}
              onCut={(e) => {
                if (copySelection()) {
                  e.clipboardData.setData("text/plain", selectedMatrix().values.map((line) => line.join("\t")).join("\n"));
                  e.preventDefault();
                  void clearSelection();
                }
              }}
              onPaste={(e) => {
                const text = e.clipboardData.getData("text/plain");
                if (text !== "") {
                  e.preventDefault();
                  pasteText(text);
                }
              }}
            >
              <table className="w-max min-w-full border-collapse text-[13px]">
                <thead className="sticky top-0 z-20 bg-surface">
                  <tr>
                    <th scope="col" className="sticky left-0 z-30 w-10 min-w-10 border-r border-b border-line bg-sunk p-0" aria-label={t("sheets.sheets")} />
                    {fields.map((field, index) => (
                      <th
                        key={field.id}
                        scope="col"
                        className={cn(
                          "min-w-44 border-r border-b border-line bg-sunk px-2 py-1 text-left font-medium",
                          field.kind === "mdx" && "w-80 min-w-80",
                          index === 0 && sheet?.frozenColumn === true && "sticky left-10 z-30",
                        )}
                      >
                        <div className="flex items-center gap-1">
                          <div className="min-w-0 flex-1">
                            <span className="block text-[11px] leading-tight text-faint">{columnLetter(index)}</span>
                            <span className="block truncate text-[12px] leading-tight">{field.name} <span className="font-normal text-faint">({field.kind})</span></span>
                          </div>
                          <DropdownMenu>
                            <DropdownMenuTrigger
                              render={<Button variant="ghost" size="icon-sm" className="size-6 shrink-0" aria-label={`${field.name} ${t("sheets.menu")}`} onMouseDown={(e) => e.preventDefault()} />}
                            >
                              <HugeiconsIcon icon={MoreVerticalIcon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="start">
                              <DropdownMenuItem onSelect={() => { setRename({ kind: "field", id: field.id, value: field.name }); }}>{t("sheets.renameColumn")}</DropdownMenuItem>
                              <DropdownMenuItem onSelect={() => sortActive("asc")} disabled={field.kind === "formula" || field.kind === "mdx"}>{t("sheets.sortAsc")}</DropdownMenuItem>
                              <DropdownMenuItem onSelect={() => sortActive("desc")} disabled={field.kind === "formula" || field.kind === "mdx"}>{t("sheets.sortDesc")}</DropdownMenuItem>
                              <DropdownMenuSeparator />
                              <DropdownMenuItem onSelect={() => setConfirm({ kind: "field", id: field.id, name: field.name })}>{t("sheets.deleteColumn")}</DropdownMenuItem>
                            </DropdownMenuContent>
                          </DropdownMenu>
                        </div>
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {shownRows.map((row) => (
                    <tr key={row._row}>
                      <th
                        scope="row"
                        className="sticky left-0 z-10 w-10 min-w-10 border-r border-b border-hair bg-sunk p-0 text-center text-[11px] font-normal text-faint tabular-nums"
                      >
                        {row._row}
                      </th>
                      {fields.map((field, index) => {
                        const key = `${row._row}:${field.id}`;
                        const cellData = row.cells[field.column];
                        if (cellData?.merge?.hidden === true) return null;
                        const literal = field.kind === "mdx" ? show(cellData?.raw) : show(cellData?.value ?? cellData?.raw);
                        const raw = show(cellData?.raw ?? "");
                        const selectedCell = active?.row === row._row && active.fieldId === field.id;
                        const editingCell = field.kind === "mdx" && editingMdx?.field === field.id && editingMdx.row === row._row;
                        const ref = { row: row._row, fieldId: field.id };
                        return (
                          <td
                            key={field.id}
                            data-cell={key}
                            data-merge={cellData?.merge?.rowspan !== undefined ? `${cellData.merge.rowspan}x${cellData.merge.colspan ?? 1}` : undefined}
                            rowSpan={cellData?.merge?.rowspan}
                            colSpan={cellData?.merge?.colspan}
                            tabIndex={-1}
                            aria-selected={selectedCell}
                            data-in-range={inRange(ref) && !selectedCell ? true : undefined}
                            onClick={(e) => {
                              select(ref, e.shiftKey || shiftClick.current);
                              shiftClick.current = false;
                            }}
                            onDoubleClick={() => { select(ref); beginEdit(); }}
                            onMouseDown={(e) => {
                              shiftClick.current = e.shiftKey;
                              if (e.shiftKey) {
                                setAnchor((current) => current ?? cell ?? ref);
                                setCell(ref);
                                return;
                              }
                              dragging.current = true;
                              setAnchor(ref);
                              setCell(ref);
                            }}
                            onMouseEnter={() => {
                              if (dragging.current) setCell(ref);
                              if (filling.current) {
                                if (!fillTargets.current.some((target) => target.row === ref.row && target.fieldId === ref.fieldId)) {
                                  fillTargets.current.push(ref);
                                }
                                setCell(ref);
                              }
                            }}
                            className={cn(
                              "h-9 border-r border-b border-hair p-0 align-top outline-none",
                              field.kind === "mdx" && "w-80 min-w-80",
                              index === 0 && sheet?.frozenColumn === true && "sticky left-10 z-10 bg-surface",
                              sheet?.frozenRow === true && row._row === shownRows[0]?._row && "sticky top-9 z-10 bg-surface",
                              selectedCell && "relative z-10 outline-2 -outline-offset-2 outline-accent",
                              inRange(ref) && !selectedCell && "bg-accent-wash",
                              styleClasses(cellData?.style),
                            )}
                          >
                            {editingCell ? (
                              <textarea
                                className="h-24 w-full resize-y bg-surface p-2 font-mono text-[12px] outline-none"
                                aria-label={`${field.name} ${row._row} MDX`}
                                value={editingMdx?.source ?? ""}
                                onChange={(e) => setEditingMdx(editingMdx === null ? null : { ...editingMdx, source: e.target.value })}
                                onKeyDown={(e) => {
                                  if (e.key === "Escape") {
                                    e.preventDefault();
                                    setEditingMdx(null);
                                  }
                                }}
                              />
                            ) : field.kind === "mdx" ? (
                              <div className={cn("px-2 py-1", literal === "" && "py-0.5")} onClick={() => select(ref)}>
                                {literal !== "" && <MdxCell source={literal} />}
                                {(literal !== "" || selectedCell) && (
                                  <button
                                    type="button"
                                    className="text-[11px] text-accent hover:underline"
                                    onClick={() => setEditingMdx({ row: row._row, field: field.id, source: raw })}
                                  >
                                    {t("sheets.editMdx")}
                                  </button>
                                )}
                              </div>
                            ) : (
                              <input
                                data-cell-input={key}
                                className="h-9 w-full bg-transparent px-2 text-[13px] outline-none"
                                aria-label={`${field.name} ${row._row}`}
                                value={drafts[key] ?? displayed(cellData?.value ?? cellData?.raw, cellData?.style?.numberFormat)}
                                onChange={(e) => setDrafts({ ...drafts, [key]: e.target.value })}
                                onFocus={() => {
                                  select(ref, shiftClick.current);
                                  setEditing(true);
                                }}
                                onBlur={() => {
                                  setEditing(false);
                                  if (committing.current.has(key)) return;
                                  const draft = drafts[key];
                                  const current = displayed(cellData?.value ?? cellData?.raw, cellData?.style?.numberFormat);
                                  if (draft !== undefined && draft !== current) void commitValue(field, row._row, draft);
                                }}
                                onKeyDown={(e) => {
                                  if (e.key === "Enter" || e.key === "Tab") {
                                    e.preventDefault();
                                    const value = e.currentTarget.value;
                                    const current = displayed(cellData?.value ?? cellData?.raw, cellData?.style?.numberFormat);
                                    if (value !== current) void commitValue(field, row._row, value);
                                    setEditing(false);
                                    move(e.key === "Enter" ? 1 : 0, e.key === "Tab" ? (e.shiftKey ? -1 : 1) : 0);
                                  } else if (e.key === "Escape") {
                                    e.preventDefault();
                                    cancelEdit();
                                  }
                                }}
                              />
                            )}
                            {cellData?.error !== undefined && <span className="block px-2 text-[11px] text-crit">{cellData.error}</span>}
                            {selectedCell && !editingCell && (
                              <button
                                type="button"
                                aria-label={t("sheets.fillHint")}
                                data-action="fill-handle"
                                title={t("sheets.fillHint")}
                                className="absolute -right-1 -bottom-1 z-20 size-2 border border-accent bg-surface hover:bg-accent"
                                onMouseDown={(e) => {
                                  e.preventDefault();
                                  e.stopPropagation();
                                  filling.current = true;
                                  fillSource.current = ref;
                                  fillTargets.current = [];
                                  setAnchor(ref);
                                }}
                                onClick={(e) => e.stopPropagation()}
                              />
                            )}
                          </td>
                        );
                      })}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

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
                      <span className="shrink-0 text-[10px] uppercase tracking-wider text-faint">{t(CHART_TYPE_KEYS[chart.type])}</span>
                      <button
                        type="button"
                        aria-label={`${t("sheets.chartRemove")} ${chart.title}`}
                        title={t("sheets.chartRemove")}
                        className="size-6 shrink-0 rounded-control text-faint hover:bg-accent-wash hover:text-accent"
                        disabled={busy}
                        onClick={() => removeChartNow(chart)}
                      >
                        <HugeiconsIcon icon={Cancel01Icon} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                      </button>
                    </header>
                    <SheetChart type={chart.type} labels={labels} series={series} title={chart.title} emptyLabel={t("sheets.chartEmpty")} />
                  </article>
                ))}
              </section>
            )}

            <div className="flex shrink-0 flex-wrap items-center gap-2 border-t border-hair bg-surface px-2 py-1.5">
              {filter !== "" && (
                <span className="flex items-center gap-1 rounded-control bg-accent-wash px-2 py-1 text-[11px] text-accent">
                  {t("sheets.filterHint")} {filter}
                  <button type="button" aria-label={t("sheets.showAll")} onClick={() => setFilter("")}><HugeiconsIcon icon={Cancel01Icon} size={12} strokeWidth={1.5} color="currentColor" aria-hidden="true" /></button>
                </span>
              )}
              <input
                ref={columnInput}
                className="h-8 w-40 rounded-control border border-line bg-surface px-2 text-[12px] outline-none focus:border-accent"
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
                <HugeiconsIcon icon={FilterIcon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                {t("sheets.filter")}
              </Button>
            </div>

        <div className="flex h-9 shrink-0 flex-wrap items-center gap-2 border-t border-hair bg-surface px-3 text-[12px]">
          {error !== "" ? (
            <span role="alert" className="min-w-0 flex-1 truncate text-crit">{error}</span>
          ) : (
            <span role="status" className="min-w-0 flex-1 truncate text-muted">
              {message}
              {message !== "" && aggregate !== null ? " · " : ""}
              {aggregate !== null && `${t("sheets.sum")}: ${aggregate.sum.toLocaleString("en-US", { maximumFractionDigits: 2 })} · ${t("sheets.average")}: ${aggregate.average.toLocaleString("en-US", { maximumFractionDigits: 2 })} · ${t("sheets.count")}: ${aggregate.count}`}
            </span>
          )}
          {workbooks !== null && workbooks.length === 0 && <span className="text-faint">{t("sheets.empty")}</span>}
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
                item.id === activeSheet ? "border-accent bg-accent-wash font-medium text-accent" : "border-transparent text-muted hover:bg-sunk hover:text-ink",
              )}
              onClick={() => {
                setActiveSheet(item.id);
                setCell(null);
                setAnchor(null);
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
                  className="ml-1.5 text-faint hover:text-crit"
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
          {icon("add-sheet-tab", t("sheets.addSheet"), Add01Icon, addSheetNow, selected === null || busy)}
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
            <input
              className="w-full rounded-control border border-line bg-surface px-2 py-1.5 text-sm outline-none focus:border-accent"
              aria-label={t("sheets.chartRange")}
              data-testid="sheets-chart-range"
              placeholder={t("sheets.chartRangeHint")}
              value={chartRange}
              disabled={busy}
              onChange={(e) => setChartRange(e.target.value)}
            />
            <input
              className="w-full rounded-control border border-line bg-surface px-2 py-1.5 text-sm outline-none focus:border-accent"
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
            <input
              autoFocus
              className="w-full rounded-control border border-line bg-surface px-2 py-1.5 text-sm outline-none focus:border-accent"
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
              focusRef(match);
            }
          }}
        >
          <DialogHeader><DialogTitle id={`${titleId}-find`}>{t("sheets.findReplace")}</DialogTitle></DialogHeader>
          <DialogBody className="space-y-2">
            <input
              autoFocus
              className="w-full rounded-control border border-line bg-surface px-2 py-1.5 text-sm outline-none focus:border-accent"
              aria-label={t("sheets.find")}
              placeholder={t("sheets.find")}
              value={findText}
              onChange={(e) => { setFindText(e.target.value); setFindIndex(-1); }}
            />
            <input
              className="w-full rounded-control border border-line bg-surface px-2 py-1.5 text-sm outline-none focus:border-accent"
              aria-label={t("sheets.replace")}
              placeholder={t("sheets.replace")}
              value={replaceText}
              onChange={(e) => setReplaceText(e.target.value)}
            />
            <p className="text-[12px] text-muted">{findText.trim() === "" ? "" : matches.length === 0 ? t("sheets.noMatches") : t("sheets.matchCount", { count: matches.length })}</p>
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
            <input
              autoFocus
              className="w-full rounded-control border border-line bg-surface px-2 py-1.5 text-sm outline-none focus:border-accent"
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
        <DialogBody><p className="text-[13px] text-muted">{t("sheets.confirmDelete")}</p></DialogBody>
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={() => setConfirm(null)}>{t("sheets.cancel")}</Button>
          <Button type="button" onClick={doDelete}>{t(confirm?.kind === "unmerge" ? "sheets.unmergeCells" : "sheets.delete")}</Button>
        </DialogFooter>
      </Dialog>
    </div>
  );
}
