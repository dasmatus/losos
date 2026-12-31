/* A small stand-in for the Sheets service, kept in memory: columns made with
 * the write that needs them, cells, styles, and the grid read back. Shared by
 * the browser tests of the grid. */

import type { Page, Route } from "playwright";
import { serve, shellRoutes } from "./harness.ts";

interface Column {
  id: string;
  name: string;
  kind: string;
  position: number;
  column: string;
}
interface Kept {
  raw?: unknown;
  value?: unknown;
  style?: unknown;
}
export interface Row {
  _row: number;
  cells: Record<string, Kept>;
}
export interface Sent {
  path: string;
  body: {
    columns?: { id: string; position: number }[];
    cells?: { row: number; field: string; value: unknown }[];
    changes?: { row: number; field: string; style: unknown }[];
  };
}

/** The rows with styles written into them. */
export function styled(rows: Row[], changes: { row: number; style: unknown }[], column: string): Row[] {
  const next = new Map(rows.map((row) => [row._row, row]));
  for (const { row, style } of changes) {
    const old = next.get(row) ?? { _row: row, cells: {} };
    next.set(row, { ...old, cells: { ...old.cells, [column]: { raw: null, value: null, ...old.cells[column], style } } });
  }
  return [...next.values()].sort((a, b) => a._row - b._row);
}

export class Service {
  #rows: Row[];
  readonly #fields: Column[];
  /** Every write, in order. */
  readonly #sent: Sent[] = [];
  /** What the next writes are refused with. */
  #refusing: string | null = null;

  constructor(fields: [name: string, kind: string][], rows: Row[]) {
    this.#fields = fields.map(([name, kind], position) => ({ id: `f${position}`, name, kind, position, column: `c${position}` }));
    this.#rows = rows;
  }

  get rows(): Row[] {
    return this.#rows;
  }

  get fields(): Column[] {
    return this.#fields;
  }

  get sent(): Sent[] {
    return this.#sent;
  }

  set refusing(reason: string | null) {
    this.#refusing = reason;
  }

  /** A column made by somebody else. */
  make(id: string, position: number): Column {
    const known = this.#fields.find((field) => field.position === position);
    if (known !== undefined) return known;
    const made = { id, name: String.fromCharCode(65 + position), kind: "any", position, column: `c${position}` };
    this.#fields.push(made);
    return made;
  }

  value(row: number, position: number): unknown {
    return this.#rows.find((line) => line._row === row)?.cells[`c${position}`]?.raw;
  }

  #write(sent: Sent): void {
    const ids = new Map((sent.body.columns ?? []).map(({ id, position }) => [id, this.make(id, position).column]));
    const column = (id: string) => ids.get(id) ?? this.#fields.find((field) => field.id === id)!.column;
    for (const { row, field, style } of sent.body.changes ?? []) this.#rows = styled(this.#rows, [{ row, style }], column(field));
    for (const { row, field, value } of sent.body.cells ?? []) {
      let line = this.#rows.find((known) => known._row === row);
      if (line === undefined) this.#rows.push((line = { _row: row, cells: {} }));
      line.cells[column(field)] = { ...line.cells[column(field)], raw: value, value };
    }
    this.#rows.sort((a, b) => a._row - b._row);
  }

  async route(page: Page): Promise<void> {
    const json = (route: Route, body: unknown, status = 200) => route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
    await page.route("**/sheets/api/**", (route) => {
      const path = new URL(route.request().url()).pathname.replace("/sheets/api/workbooks", "");
      if (route.request().method() !== "GET") {
        if (this.#refusing !== null) return json(route, { error: this.#refusing }, 400);
        const sent = { path: path.replace("/w1/sheets/s1", ""), body: route.request().postDataJSON() as Sent["body"] };
        this.#sent.push(sent);
        this.#write(sent);
        return json(route, { ok: true, fields: this.#fields });
      }
      if (path === "") return json(route, [{ id: "w1", name: "Budget" }]);
      if (path === "/w1/sheets") return json(route, [{ id: "s1", name: "Data", fields: this.#fields }]);
      return json(route, path.endsWith("/rows") ? this.#rows : []);
    });
  }
}

/** Serves the page and opens it over a service. */
export async function sheetsPage(browser: import("playwright").Browser): Promise<{ open: (service: Service) => Promise<{ page: Page; errors: string[] }>; close: () => Promise<void> }> {
  const { origin, close } = await serve({ csp: true });
  const open = async (service: Service) => {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: "en-US" });
    page.setDefaultTimeout(10_000);
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(String(error)));
    page.on("console", (line) => {
      if (line.type() === "error" && !line.text().includes("400")) errors.push(line.text());
    });
    await shellRoutes(page);
    await service.route(page);
    await page.goto(`${origin}/sheets`);
    await page.locator('[data-cell^="1:"]').first().waitFor();
    return { page, errors };
  };
  return { open, close: async () => void (await close()) };
}
