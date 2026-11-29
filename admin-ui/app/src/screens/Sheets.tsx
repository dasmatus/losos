/* LosOS Sheets: the client-rendered grid and SQL view of one libSQL file.
 *
 * Every byte on this page comes from /sheets/api/, which nginx proxies to
 * the hardened losos-sheets service on a Unix socket. The grid is React
 * state; nothing is server-rendered. The two Rust pieces imported below run
 * in WebAssembly here: the formula engine from backend/sheets-core and the
 * MDX renderer from backend/mdx, whose sanitizer is the only thing that
 * ever turns a cell's MDX source into HTML.
 */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { useT } from "@/lib/i18n-react";
import { PaneHeader } from "@/screens/settings/rows";
import { loadMdx, renderMdx } from "@/mdx/wasm";
import { formulaSql, formulaValue } from "@/sheets/wasm";

const API = "/sheets/api";
const KINDS = ["text", "number", "boolean", "date", "formula", "mdx"] as const;
type Kind = (typeof KINDS)[number];

interface Workbook {
  id: string;
  name: string;
}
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
  return <div className="mdx-document text-sm" dangerouslySetInnerHTML={{ __html: html }} />;
}

export default function Sheets() {
  const t = useT();
  const [workbooks, setWorkbooks] = React.useState<Workbook[] | null>(null);
  const [selected, setSelected] = React.useState<string | null>(null);
  const [sheets, setSheets] = React.useState<SheetInfo[]>([]);
  const [activeSheet, setActiveSheet] = React.useState<string | null>(null);
  const [rows, setRows] = React.useState<GridRow[]>([]);
  const [mode, setMode] = React.useState<"grid" | "sql">("grid");
  const [sql, setSql] = React.useState("SELECT * FROM \"s_example\" LIMIT 100");
  const [result, setResult] = React.useState<QueryResult | null>(null);
  const [newName, setNewName] = React.useState("");
  const [newField, setNewField] = React.useState("");
  const [fieldKind, setFieldKind] = React.useState<Kind>("text");
  const [editingMdx, setEditingMdx] = React.useState<{ row: number; field: string; source: string } | null>(null);
  const [drafts, setDrafts] = React.useState<Record<string, string>>({});
  const [formulaPreviews, setFormulaPreviews] = React.useState<Record<string, string>>({});
  const [message, setMessage] = React.useState("");
  const [error, setError] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const sheet = sheets.find((s) => s.id === activeSheet) ?? null;

  const refreshWorkbooks = React.useCallback(async () => {
    const list = await api<Workbook[]>("/workbooks");
    setWorkbooks(list);
    return list;
  }, []);

  React.useEffect(() => {
    let live = true;
    void refreshWorkbooks()
      .then((list) => {
        if (live && list.length > 0 && selected === null) setSelected(list[0]?.id ?? null);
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

  return (
    <div aria-busy={busy}>
      <PaneHeader title={t("sheets.title")} summary={t("sheets.summary")} />
      <Card className="flex flex-col gap-4 p-5">
        <div className="flex flex-wrap items-center gap-2">
          <input
            className="rounded-control border border-line bg-surface px-2 py-1 text-sm"
            aria-label={t("sheets.name")}
            placeholder={t("sheets.name")}
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
          />
          <Button
            type="button"
            disabled={busy || newName.trim() === ""}
            onClick={() =>
              act(async () => {
                const made = await api<Workbook>("/workbooks", {
                  method: "POST",
                  body: JSON.stringify({ name: newName }),
                });
                setNewName("");
                await refreshWorkbooks();
                setSelected(made.id);
              })
            }
          >
            {t("sheets.new")}
          </Button>
          <label className="cursor-pointer">
            <input
              type="file"
              className="hidden"
              accept=".xlsx,.xlsm,.xls"
              onChange={(e) => upload("excel", e.target.files?.[0])}
            />
            <span className="rounded-control border border-line px-3 py-2 text-sm">{t("sheets.importExcel")}</span>
          </label>
          <label className="cursor-pointer">
            <input
              type="file"
              className="hidden"
              accept=".sheets"
              onChange={(e) => upload("sheets", e.target.files?.[0])}
            />
            <span className="rounded-control border border-line px-3 py-2 text-sm">{t("sheets.importFile")}</span>
          </label>
          {selected && (
            <a
              className="rounded-control border border-line px-3 py-2 text-sm"
              href={`${API}/workbooks/${selected}/export`}
              download={`${selected}.sheets`}
            >
              {t("sheets.export")}
            </a>
          )}
        </div>
        {error && <p className="text-sm text-crit">{error}</p>}
        {message && <p className="text-sm text-ok">{message}</p>}
        {workbooks !== null && workbooks.length === 0 && <p className="text-muted">{t("sheets.empty")}</p>}
        {workbooks !== null && workbooks.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {workbooks.map((book) => (
              <Button
                key={book.id}
                type="button"
                variant={book.id === selected ? "default" : "outline"}
                onClick={() => setSelected(book.id)}
              >
                {book.name}
              </Button>
            ))}
          </div>
        )}
        {selected && (
          <>
            <div className="flex flex-wrap items-center gap-2">
              {sheets.map((s) => (
                <Button
                  key={s.id}
                  type="button"
                  variant={s.id === activeSheet ? "default" : "outline"}
                  onClick={() => setActiveSheet(s.id)}
                >
                  {s.name}
                </Button>
              ))}
              <Button
                type="button"
                variant="outline"
                disabled={busy}
                onClick={() =>
                  act(async () => {
                    await api(`/workbooks/${selected}/sheets`, {
                      method: "POST",
                      body: JSON.stringify({ name: `Sheet ${sheets.length + 1}` }),
                    });
                    await loadSheets(selected);
                  })
                }
              >
                {t("sheets.addSheet")}
              </Button>
              <Button type="button" variant="outline" onClick={() => setMode(mode === "grid" ? "sql" : "grid")}>
                {mode === "grid" ? t("sheets.sql") : t("sheets.grid")}
              </Button>
            </div>
            {mode === "grid" && sheet && (
              <div className="overflow-x-auto">
                <table className="w-full border-collapse text-sm">
                  <thead>
                    <tr>
                      <th className="border-b border-line p-2 text-left text-muted">#</th>
                      {sheet.fields.map((field) => (
                        <th key={field.id} className="border-b border-line p-2 text-left">
                          {field.name} <span className="text-faint">({field.kind})</span>
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {rows.map((row) => (
                      <tr key={row._row}>
                        <td className="border-b border-hair p-2 text-faint">{row._row}</td>
                        {sheet.fields.map((field) => {
                          const cell = row.cells[field.column];
                          const key = `${row._row}:${field.id}`;
                          const literal = field.kind === "mdx" ? show(cell?.raw) : show(cell?.value ?? cell?.raw);
                          return (
                            <td key={field.id} className="border-b border-hair p-2 align-top">
                              {field.kind === "mdx" && editingMdx?.field !== field.id ? (
                                <div onClick={() => setEditingMdx({ row: row._row, field: field.id, source: literal })}>
                                  <MdxCell source={literal} />
                                  <button type="button" className="text-xs text-accent" onClick={() => setEditingMdx({ row: row._row, field: field.id, source: literal })}>
                                    {t("sheets.editMdx")}
                                  </button>
                                </div>
                              ) : (
                                <input
                                  className="w-full rounded-control border border-line bg-surface px-2 py-1"
                                  aria-label={`${field.name} ${row._row}`}
                                  value={drafts[key] ?? literal}
                                  onChange={(e) => setDrafts({ ...drafts, [key]: e.target.value })}
                                  onBlur={() => {
                                    const draft = drafts[key];
                                    if (draft !== undefined && draft !== literal) commit(field, row._row, draft);
                                  }}
                                />
                              )}
                              {cell?.error && <span className="block text-xs text-crit">{cell.error}</span>}
                            </td>
                          );
                        })}
                      </tr>
                    ))}
                  </tbody>
                </table>
                <div className="mt-3 flex flex-wrap items-center gap-2">
                  <input
                    className="rounded-control border border-line bg-surface px-2 py-1 text-sm"
                    aria-label={t("sheets.name")}
                    placeholder={t("sheets.name")}
                    value={newField}
                    onChange={(e) => setNewField(e.target.value)}
                  />
                  <select
                    className="rounded-control border border-line bg-surface px-2 py-1 text-sm"
                    aria-label={t("sheets.kind")}
                    value={fieldKind}
                    onChange={(e) => setFieldKind(e.target.value as Kind)}
                  >
                    {KINDS.map((kind) => (
                      <option key={kind} value={kind}>
                        {kind}
                      </option>
                    ))}
                  </select>
                  <Button
                    type="button"
                    variant="outline"
                    disabled={busy || newField.trim() === ""}
                    onClick={() =>
                      act(async () => {
                        await api(`/workbooks/${selected}/sheets/${sheet.id}/fields`, {
                          method: "POST",
                          body: JSON.stringify({ name: newField, kind: fieldKind }),
                        });
                        setNewField("");
                        await loadSheets(selected);
                      })
                    }
                  >
                    {t("sheets.addField")}
                  </Button>
                  <button
                    type="button"
                    className="text-sm text-accent"
                    onClick={() => {
                      if (editingMdx) commit(sheet.fields.find((f) => f.id === editingMdx.field) ?? sheet.fields[0]!, editingMdx.row, editingMdx.source);
                    }}
                  >
                    {t("sheets.saved")}
                  </button>
                </div>
              </div>
            )}
            {mode === "sql" && (
              <div className="flex flex-col gap-3">
                <p className="text-sm text-muted">{t("sheets.queryHint")}</p>
                <textarea
                  className="min-h-24 w-full rounded-control border border-line bg-surface p-2 font-mono text-sm"
                  aria-label="SQL"
                  value={sql}
                  onChange={(e) => setSql(e.target.value)}
                />
                <Button
                  type="button"
                  disabled={busy}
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
                  {t("sheets.run")}
                </Button>
                {result && (
                  <div className="overflow-x-auto">
                    <table className="w-full border-collapse text-sm">
                      <thead>
                        <tr>
                          {result.columns.map((column, i) => (
                            <th key={i} className="border-b border-line p-2 text-left">
                              {column}
                            </th>
                          ))}
                        </tr>
                      </thead>
                      <tbody>
                        {result.rows.map((row, i) => (
                          <tr key={i}>
                            {row.map((cell, j) => (
                              <td key={j} className="border-b border-hair p-2">
                                {show(cell)}
                              </td>
                            ))}
                          </tr>
                        ))}
                      </tbody>
                    </table>
                    {result.truncated && <p className="text-xs text-muted">…</p>}
                  </div>
                )}
                {sheet && sheet.fields.some((f) => f.kind === "formula") && (
                  <p className="font-mono text-xs text-faint">
                    {sheet.fields
                      .filter((f) => f.kind === "formula")
                      .map((f) => `${f.name}: ${formulaPreviews[f.id] ?? ""}`)
                      .join(" · ")}
                  </p>
                )}
              </div>
            )}
          </>
        )}
      </Card>
    </div>
  );
}

