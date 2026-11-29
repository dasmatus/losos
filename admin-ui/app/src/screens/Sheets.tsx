/* LosOS Sheets: the client-rendered grid and SQL view of one libSQL file.
 *
 * Every byte on this page comes from /sheets/api/, which nginx proxies to
 * the hardened losos-sheets service on a Unix socket. The grid is React
 * state; nothing is server-rendered. The two Rust pieces imported below run
 * in WebAssembly here: the formula engine from backend/sheets-core and the
 * MDX renderer from backend/mdx, whose sanitizer is the only thing that
 * ever turns a cell's MDX source into HTML.
 *
 * The page is a spreadsheet workspace in the look of LosOS Office: the
 * ribbon is the one in cloud/office/paper/ribbon.tsx, and the grid, the
 * name box and the formula bar sit under it in one framed document, with
 * the sheet tabs along its foot. The SQL view is the same workbook through
 * the query endpoint, never a separate database.
 */

import * as React from "react";
import { useSearchParams } from "react-router-dom";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  Add01Icon,
  ArrowDown01Icon,
  Download02Icon,
  FileAddIcon,
  FileInputIcon,
  FileSpreadsheetIcon,
  GridViewIcon,
  PlayIcon,
  Table01Icon,
  Upload01Icon,
} from "@hugeicons/core-free-icons";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { loadMdx, renderMdx } from "@/mdx/wasm";
import { PaneHeader } from "@/screens/settings/rows";
import { createWorkbook, type Workbook } from "@/sheets/api";
import { formulaSql, formulaValue } from "@/sheets/wasm";

const API = "/sheets/api";
const KINDS = ["text", "number", "boolean", "date", "formula", "mdx"] as const;
type Kind = (typeof KINDS)[number];

interface Field {
  id: string;
  name: string;
  kind: Kind;
  position: number;
  column: string;
}
interface SheetInfo {
  id: string;
  name: string;
  fields: Field[];
}
interface CellData {
  raw: unknown;
  value: unknown;
  error?: string;
}
interface GridRow {
  _row: number;
  cells: Record<string, CellData>;
}
interface QueryResult {
  columns: string[];
  rows: unknown[][];
  truncated: boolean;
}
interface CellRef {
  row: number;
  fieldId: string;
}

class SheetsError extends Error {}

async function api<T>(path: string, init?: RequestInit): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`${API}${path}`, {
      ...init,
      credentials: "same-origin",
      headers: init?.body ? { "Content-Type": "application/json", ...init.headers } : init?.headers,
    });
  } catch {
    throw new SheetsError("the Sheets service is not reachable");
  }
  if (!response.ok) {
    throw new SheetsError((await response.text()).slice(0, 400));
  }
  return (await response.json()) as T;
}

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

function MdxCell({ source }: { source: string }) {
  const [html, setHtml] = React.useState("");
  React.useEffect(() => {
    let live = true;
    setHtml("");
    void loadMdx()
      .then(() => {
        const rendered = renderMdx(source, "mdx");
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
  return <div className="mdx-document text-[13px]" dangerouslySetInnerHTML={{ __html: html }} />;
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
  const [mode, setMode] = React.useState<"grid" | "sql">("grid");
  const [sql, setSql] = React.useState("SELECT * FROM \"s_example\" LIMIT 100");
  const [result, setResult] = React.useState<QueryResult | null>(null);
  const [newBook, setNewBook] = React.useState(false);
  const [newName, setNewName] = React.useState("");
  const [newField, setNewField] = React.useState("");
  const [fieldKind, setFieldKind] = React.useState<Kind>("text");
  const [cell, setCell] = React.useState<CellRef | null>(null);
  const [editingMdx, setEditingMdx] = React.useState<{ row: number; field: string; source: string } | null>(null);
  const [drafts, setDrafts] = React.useState<Record<string, string>>({});
  const [formulaPreviews, setFormulaPreviews] = React.useState<Record<string, string>>({});
  const [message, setMessage] = React.useState("");
  const [error, setError] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const excelInput = React.useRef<HTMLInputElement>(null);
  const sheetsInput = React.useRef<HTMLInputElement>(null);
  const columnInput = React.useRef<HTMLInputElement>(null);
  const exportLink = React.useRef<HTMLAnchorElement>(null);
  const sheet = sheets.find((s) => s.id === activeSheet) ?? null;
  const workbook = workbooks?.find((b) => b.id === selected) ?? null;

  // The rows the grid draws: what the API holds, then enough empty rows to
  // read as a spreadsheet. Writing one asks the service to insert it.
  const lastRow = rows.reduce((max, row) => Math.max(max, row._row), 0);
  const shownRows: GridRow[] =
    rows.length === 0
      ? Array.from({ length: 10 }, (_, i) => ({ _row: i + 1, cells: {} }))
      : [...rows, ...Array.from({ length: 8 }, (_, i) => ({ _row: lastRow + i + 1, cells: {} }))];

  const active = cell ?? (shownRows[0] !== undefined && sheet?.fields[0] !== undefined ? { row: shownRows[0]._row, fieldId: sheet.fields[0].id } : null);
  const activeField = sheet?.fields.find((f) => f.id === active?.fieldId) ?? null;
  const activeRow = shownRows.find((r) => r._row === active?.row) ?? null;
  const activeKey = active === null ? "" : `${active.row}:${active.fieldId}`;
  const activeRaw = activeField !== null && activeRow !== null ? show(activeRow.cells[activeField.column]?.raw ?? "") : "";
  const formulaText = drafts[activeKey] ?? activeRaw;
  const nameBox = active !== null && activeField !== null && sheet !== null ? `${columnLetter(sheet.fields.indexOf(activeField))}${active.row}` : "";

  const refreshWorkbooks = React.useCallback(async () => {
    const list = await api<Workbook[]>("/workbooks");
    setWorkbooks(list);
    return list;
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
    const list = await api<SheetInfo[]>(`/workbooks/${id}/sheets`);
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

  const loadRows = React.useCallback(async (id: string, sheet: string) => {
    const list = await api<GridRow[]>(`/workbooks/${id}/sheets/${sheet}/rows`);
    setRows(list);
    setDrafts({});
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

  // The query view always addresses the sheet shown in the grid.
  React.useEffect(() => {
    if (activeSheet !== null) setSql(`SELECT * FROM "s_${activeSheet}" LIMIT 100`);
  }, [activeSheet]);

  React.useEffect(() => {
    if (!sheet) return;
    let live = true;
    const table = `s_${sheet.id}`;
    void Promise.all(
      sheet.fields
        .filter((field) => field.kind === "formula")
        .map(async (field) => {
          const source = show(rows[0]?.cells[field.column]?.raw ?? "");
          if (!source) return [field.id, ""] as const;
          try {
            return [field.id, await formulaSql(source.startsWith("=") ? source : `=${source}`, table)] as const;
          } catch {
            return [field.id, ""] as const;
          }
        }),
    ).then((pairs) => {
      if (live) setFormulaPreviews(Object.fromEntries(pairs));
    });
    return () => {
      live = false;
    };
  }, [sheet, rows]);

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
      if (!response.ok) throw new SheetsError((await response.text()).slice(0, 400));
      const imported = (await response.json()) as { workbook: Workbook; notes?: { message: string }[] };
      await refreshWorkbooks();
      setSelected(imported.workbook.id);
      setMessage(imported.notes?.length ? `${t("sheets.notes")}: ${imported.notes.map((n) => n.message).join("; ")}` : t("sheets.saved"));
    });
  };

  const commit = (field: Field, row: number, raw: string) => {
    if (selected === null || activeSheet === null) return;
    const source = editingMdx?.field === field.id && editingMdx.row === row ? editingMdx.source : raw;
    void act(async () => {
      const value: unknown = field.kind === "number" && source.trim() !== "" ? Number(source) : field.kind === "boolean" ? source === "true" : source;
      let preview = "";
      if (field.kind === "formula" && source.trim() !== "") {
        const table = rows.map((r) => {
          const object: Record<string, unknown> = { _row: r._row };
          for (const f of sheet?.fields ?? []) object[f.column] = r.cells[f.column]?.raw ?? null;
          return object;
        });
        const current = table.find((r) => r._row === row) ?? { _row: row };
        try {
          preview = show(await formulaValue(source.startsWith("=") ? source : `=${source}`, current, table));
        } catch {
          preview = "";
        }
      }
      await api(`/workbooks/${selected}/sheets/${activeSheet}/cells`, {
        method: "PUT",
        body: JSON.stringify({ row, field: field.id, value }),
      });
      setEditingMdx(null);
      setMessage(preview === "" ? t("sheets.saved") : `${t("sheets.saved")} · ${preview}`);
    });
  };

  const newWorkbook = (name: string) =>
    act(async () => {
      const made = await createWorkbook(name);
      setNewName("");
      await refreshWorkbooks();
      setSelected(made.id);
    });

  const icon = (key: string, label: string, image: IconSvgElement, onClick: () => void, disabled = busy) => (
    <Tooltip key={key}>
      <TooltipTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            data-action={key}
            className="size-7"
            disabled={disabled}
            onMouseDown={(e) => e.preventDefault()}
            onClick={onClick}
          />
        }
      >
        <HugeiconsIcon icon={image} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </TooltipTrigger>
      <TooltipContent side="bottom">{label}</TooltipContent>
    </Tooltip>
  );

  const rule = <span aria-hidden="true" className="mx-1.5 h-5 w-px shrink-0 bg-line" />;

  return (
    <div aria-busy={busy}>
      <PaneHeader title={t("sheets.title")} summary={t("sheets.summary")} />
      <div className="flex h-[min(74dvh,760px)] min-h-[520px] flex-col overflow-hidden rounded-card border border-line bg-surface shadow-card">
        <div
          role="toolbar"
          aria-label={t("office.toolbar")}
          className="flex min-h-11 shrink-0 flex-wrap items-center gap-x-0.5 gap-y-1 border-b border-hair bg-surface px-2 py-1.5 sm:px-3"
          data-testid="sheets-toolbar"
        >
          <DropdownMenu>
            <DropdownMenuTrigger
              render={<Button variant="ghost" size="sm" className="max-w-52 gap-1.5 font-medium" data-testid="sheets-workbook" onMouseDown={(e) => e.preventDefault()} />}
            >
              <HugeiconsIcon icon={FileSpreadsheetIcon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              <span className="truncate">{workbook?.name ?? t("sheets.new")}</span>
              <HugeiconsIcon icon={ArrowDown01Icon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start">
              {(workbooks ?? []).map((book) => (
                <DropdownMenuItem key={book.id} onSelect={() => setSelected(book.id)}>
                  {book.name}
                </DropdownMenuItem>
              ))}
              <DropdownMenuItem onSelect={() => setNewBook(true)}>{t("sheets.new")}</DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
          {rule}
          {icon("new", t("sheets.new"), FileAddIcon, () => setNewBook(true), false)}
          {icon("import-excel", t("sheets.importExcel"), Upload01Icon, () => excelInput.current?.click(), false)}
          {icon("import-sheets", t("sheets.importFile"), FileInputIcon, () => sheetsInput.current?.click(), false)}
          {icon("export", t("sheets.export"), Download02Icon, () => exportLink.current?.click(), selected === null)}
          {rule}
          {icon("add-sheet", t("sheets.addSheet"), Add01Icon, () => {
            if (selected === null) return;
            void act(async () => {
              await api(`/workbooks/${selected}/sheets`, {
                method: "POST",
                body: JSON.stringify({ name: `Sheet ${sheets.length + 1}` }),
              });
              await loadSheets(selected);
            });
          }, selected === null)}
          {icon("add-column", t("sheets.addField"), Table01Icon, () => columnInput.current?.focus(), sheet === null)}
          {rule}
          <DropdownMenu>
            <DropdownMenuTrigger
              render={<Button variant="ghost" size="sm" data-testid="sheets-view-menu" onMouseDown={(e) => e.preventDefault()} />}
            >
              <HugeiconsIcon icon={GridViewIcon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              {t("sheets.view")}
              <HugeiconsIcon icon={ArrowDown01Icon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start">
              <DropdownMenuItem onSelect={() => setMode("grid")}>{t("sheets.grid")}</DropdownMenuItem>
              <DropdownMenuItem onSelect={() => setMode("sql")}>{t("sheets.sql")}</DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>

        {mode === "grid" && (
          <>
            <div className="flex h-9 shrink-0 items-stretch border-b border-hair bg-surface">
              <div
                className={cn(
                  "flex w-20 shrink-0 items-center justify-center border-r border-line font-mono text-[12px] text-muted",
                  nameBox !== "" && "text-accent",
                )}
                aria-label={t("sheets.nameBox")}
                data-testid="sheets-name-box"
              >
                {nameBox}
              </div>
              <span aria-hidden="true" className="flex w-9 shrink-0 items-center justify-center font-serif text-[15px] italic text-accent">
                fx
              </span>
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
                  if (draft !== undefined && draft !== activeRaw) commit(activeField, active.row, draft);
                }}
                onKeyDown={(e) => {
                  if (e.key === "Enter") e.currentTarget.blur();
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
                    if (field !== undefined) commit(field, editingMdx.row, editingMdx.source);
                  }}
                >
                  {t("sheets.apply")}
                </Button>
              )}
            </div>
            <div className="min-h-0 flex-1 overflow-auto bg-surface" data-testid="sheets-grid">
              <table className="w-max min-w-full border-collapse text-[13px]">
                <thead className="sticky top-0 z-20 bg-surface">
                  <tr>
                    <th
                      scope="col"
                      className="sticky left-0 z-30 w-10 min-w-10 border-r border-b border-line bg-sunk p-0"
                      aria-label={t("sheets.sheets")}
                    />
                    {sheet?.fields.map((field, index) => (
                      <th
                        key={field.id}
                        scope="col"
                        className={cn(
                          "min-w-44 border-r border-b border-line bg-sunk px-2 py-1 text-left font-medium",
                          field.kind === "mdx" && "w-80 min-w-80",
                        )}
                      >
                        <span className="block text-[11px] leading-tight text-faint">{columnLetter(index)}</span>
                        <span className="block truncate text-[12px] leading-tight">
                          {field.name} <span className="font-normal text-faint">({field.kind})</span>
                        </span>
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
                      {sheet?.fields.map((field) => {
                        const key = `${row._row}:${field.id}`;
                        const cellData = row.cells[field.column];
                        const literal = field.kind === "mdx" ? show(cellData?.raw) : show(cellData?.value ?? cellData?.raw);
                        const raw = show(cellData?.raw ?? "");
                        const selectedCell = active?.row === row._row && active.fieldId === field.id;
                        const editing = field.kind === "mdx" && editingMdx?.field === field.id && editingMdx.row === row._row;
                        return (
                          <td
                            key={field.id}
                            aria-selected={selectedCell}
                            onClick={() => setCell({ row: row._row, fieldId: field.id })}
                            className={cn(
                              "h-9 border-r border-b border-hair p-0 align-top",
                              field.kind === "mdx" && "w-80 min-w-80",
                              selectedCell && "relative z-10 outline-2 -outline-offset-2 outline-accent",
                            )}
                          >
                            {editing ? (
                              <textarea
                                className="h-24 w-full resize-y bg-surface p-2 font-mono text-[12px] outline-none"
                                aria-label={`${field.name} ${row._row} MDX`}
                                value={editingMdx.source}
                                onChange={(e) => setEditingMdx({ ...editingMdx, source: e.target.value })}
                              />
                            ) : field.kind === "mdx" ? (
                              <div className={cn("px-2 py-1", literal === "" && "py-0.5")} onClick={() => setCell({ row: row._row, fieldId: field.id })}>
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
                                className="h-9 w-full bg-transparent px-2 text-[13px] outline-none"
                                aria-label={`${field.name} ${row._row}`}
                                value={drafts[key] ?? literal}
                                onChange={(e) => setDrafts({ ...drafts, [key]: e.target.value })}
                                onFocus={() => setCell({ row: row._row, fieldId: field.id })}
                                onBlur={() => {
                                  const draft = drafts[key];
                                  if (draft !== undefined && draft !== literal) commit(field, row._row, draft);
                                }}
                                onKeyDown={(e) => {
                                  if (e.key === "Enter") e.currentTarget.blur();
                                }}
                              />
                            )}
                            {cellData?.error !== undefined && <span className="block px-2 text-[11px] text-crit">{cellData.error}</span>}
                          </td>
                        );
                      })}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <div className="flex shrink-0 flex-wrap items-center gap-2 border-t border-hair bg-surface px-2 py-1.5">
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
                onChange={(e) => setFieldKind(e.target.value as Kind)}
              >
                {KINDS.map((kind) => (
                  <NativeSelectOption key={kind} value={kind}>
                    {kind}
                  </NativeSelectOption>
                ))}
              </NativeSelect>
              <Button
                type="button"
                variant="ghost"
                size="sm"
                disabled={busy || sheet === null || newField.trim() === ""}
                onClick={() => {
                  if (sheet === null || selected === null) return;
                  void act(async () => {
                    await api(`/workbooks/${selected}/sheets/${sheet.id}/fields`, {
                      method: "POST",
                      body: JSON.stringify({ name: newField, kind: fieldKind }),
                    });
                    setNewField("");
                    await loadSheets(selected);
                  });
                }}
              >
                {t("sheets.addField")}
              </Button>
            </div>
          </>
        )}

        {mode === "sql" && (
          <div className="flex min-h-0 flex-1 flex-col">
            <div className="shrink-0 border-b border-hair bg-surface px-3 py-2">
              <p className="mb-1.5 text-[12px] text-muted">{t("sheets.queryHint")}</p>
              <div className="flex items-start gap-2">
                <textarea
                  className="min-h-20 min-w-0 flex-1 rounded-control border border-line bg-surface p-2 font-mono text-[13px] outline-none focus:border-accent"
                  aria-label={t("sheets.sql")}
                  value={sql}
                  onChange={(e) => setSql(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key !== "Enter" || !e.ctrlKey) return;
                    e.preventDefault();
                    void act(async () => {
                      const out = await api<QueryResult>(`/workbooks/${selected}/query`, { method: "POST", body: JSON.stringify({ sql }) });
                      setResult(out);
                    });
                  }}
                />
                <Button
                  type="button"
                  className="shrink-0"
                  disabled={busy || selected === null}
                  onClick={() =>
                    act(async () => {
                      const out = await api<QueryResult>(`/workbooks/${selected}/query`, {
                        method: "POST",
                        body: JSON.stringify({ sql }),
                      });
                      setResult(out);
                    })
                  }
                >
                  <HugeiconsIcon icon={PlayIcon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                  {t("sheets.run")}
                </Button>
              </div>
            </div>
            <div className="min-h-0 flex-1 overflow-auto bg-surface" data-testid="sheets-query-result">
              <table className="w-max min-w-full border-collapse text-[13px]">
                <thead className="sticky top-0 z-20 bg-surface">
                  <tr>
                    <th scope="col" className="sticky left-0 z-30 w-10 min-w-10 border-r border-b border-line bg-sunk p-0" aria-label={t("sheets.sheets")} />
                    {result?.columns.map((column, index) => (
                      <th
                        key={index}
                        scope="col"
                        className="min-w-44 border-r border-b border-line bg-sunk px-2 py-1 text-left font-medium"
                      >
                        <span className="block text-[11px] leading-tight text-faint">{columnLetter(index)}</span>
                        <span className="block truncate text-[12px] leading-tight">{column}</span>
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {result?.rows.map((row, index) => (
                    <tr key={index}>
                      <th
                        scope="row"
                        className="sticky left-0 z-10 w-10 min-w-10 border-r border-b border-hair bg-sunk p-0 text-center text-[11px] font-normal text-faint tabular-nums"
                      >
                        {index + 1}
                      </th>
                      {row.map((value, column) => (
                        <td key={column} className="h-9 min-w-44 border-r border-b border-hair px-2 align-middle">
                          {show(value)}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
              {result?.truncated === true && <p className="px-2 py-1 text-[11px] text-muted">…</p>}
            </div>
          </div>
        )}

        <div className="flex h-9 shrink-0 items-center gap-2 border-t border-line bg-surface px-3 text-[12px]">
          {error !== "" ? (
            <span role="alert" className="min-w-0 flex-1 truncate text-crit">
              {error}
            </span>
          ) : (
            <span role="status" className="min-w-0 flex-1 truncate text-muted">
              {message}
              {message !== "" && sheet !== null && sheet.fields.some((f) => f.kind === "formula") ? " · " : ""}
              {sheet !== null &&
                sheet.fields
                  .filter((f) => f.kind === "formula")
                  .map((f) => `${f.name}: ${formulaPreviews[f.id] ?? ""}`)
                  .join(" · ")}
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
                item.id === activeSheet
                  ? "border-accent bg-accent-wash font-medium text-accent"
                  : "border-transparent text-muted hover:bg-sunk hover:text-ink",
              )}
              onClick={() => {
                setActiveSheet(item.id);
                setCell(null);
                setEditingMdx(null);
              }}
            >
              {item.name}
            </button>
          ))}
          {icon("add-sheet-tab", t("sheets.addSheet"), Add01Icon, () => {
            if (selected === null) return;
            void act(async () => {
              await api(`/workbooks/${selected}/sheets`, {
                method: "POST",
                body: JSON.stringify({ name: `Sheet ${sheets.length + 1}` }),
              });
              await loadSheets(selected);
            });
          }, selected === null || busy)}
          <span className="ml-auto" />
          <div role="group" aria-label={t("sheets.view")} className="flex items-center gap-0.5 rounded-control bg-sunk p-0.5">
            <Button
              type="button"
              variant={mode === "grid" ? "secondary" : "ghost"}
              size="sm"
              aria-pressed={mode === "grid"}
              className="h-7"
              onClick={() => setMode("grid")}
            >
              {t("sheets.grid")}
            </Button>
            <Button
              type="button"
              variant={mode === "sql" ? "secondary" : "ghost"}
              size="sm"
              aria-pressed={mode === "sql"}
              className="h-7"
              onClick={() => setMode("sql")}
            >
              {t("sheets.sql")}
            </Button>
          </div>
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

      <Dialog open={newBook} onOpenChange={setNewBook} labelledBy={titleId}>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (newName.trim() === "" || busy) return;
            const name = newName;
            setNewBook(false);
            void newWorkbook(name);
          }}
        >
          <DialogHeader>
            <DialogTitle id={titleId}>{t("sheets.new")}</DialogTitle>
          </DialogHeader>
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
            <Button type="button" variant="ghost" onClick={() => setNewBook(false)}>
              {t("sheets.cancel")}
            </Button>
            <Button type="submit" disabled={newName.trim() === "" || busy}>
              {t("sheets.new")}
            </Button>
          </DialogFooter>
        </form>
      </Dialog>
    </div>
  );
}
