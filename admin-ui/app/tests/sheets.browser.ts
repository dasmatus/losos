/* LosOS Sheets: the CSR page against a stubbed /sheets/api/. Checks that
 * the page opens in the shell, that the grid draws rows from the API, and
 * that MDX cells render through the wasm sanitizer with no script element.
 * Also checks that Cloud's files bar makes a workbook through the same API
 * and opens it in Sheets, selected by the id the service returned, and that
 * unified search finds both the Sheets page and a workbook by name.
 * The API is stubbed in the browser; the wasm packages are the real ones
 * the production bundle ships. */

import type { Route } from "playwright";
import assert from "./assert.ts";
import { launch, runner, serve, shellRoutes } from "./harness.ts";

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });

interface Write {
  path: string;
  method: string;
  body: unknown;
}
interface StoredChart {
  id: string;
  sheet: string;
  type: string;
  title: string;
  range: { startRow: number; endRow: number; fields: string[] };
}
interface State {
  rows: unknown[];
  charts: StoredChart[];
}
interface Context {
  page: import("playwright").Page;
  context: import("playwright").BrowserContext;
  errors: string[];
  writes: Write[];
  state: State;
}

/** The stubbed rows are mutable so a chart can be checked after an edit. */
function fixtureRows(): unknown[] {
  return [
    {
      _row: 2,
      cells: {
        c0: { raw: "# Rich\n\n<script>alert(1)</script>\nText", value: "# Rich\n\n<script>alert(1)</script>\nText" },
        c1: { raw: 4, value: 4 },
        c2: { raw: "=c1*2", value: 8 },
      },
    },
    {
      _row: 3,
      cells: {
        c0: {
          raw: "## Details\n\n- alpha\n- beta\n\n> quoted\n\n<Callout type=\"note\">Safe</Callout>\n\n[ok](https://example.com)",
          value: "## Details\n\n- alpha\n- beta\n\n> quoted\n\n<Callout type=\"note\">Safe</Callout>\n\n[ok](https://example.com)",
        },
        c1: { raw: 2, value: 2 },
        c2: { raw: "=c1*2", value: 4 },
      },
    },
  ];
}

async function open(): Promise<Context> {
  const context = await browser.newContext({ viewport: { width: 1440, height: 1000 }, locale: "en-US" });
  const page = await context.newPage();
  await shellRoutes(page);
  const errors: string[] = [];
  const writes: Write[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await page.route("**/sheets/api/workbooks", (route) =>
    json(route, 200, [{ id: "demo01", name: "Budget" }]),
  );
  await page.route("**/sheets/api/workbooks/demo01/sheets", (route) =>
    json(route, 200, [
      {
        id: "sheet01",
        name: "Data",
        fields: [
          { id: "f1", sheet: "sheet01", name: "Note", kind: "mdx", position: 0, column: "c0" },
          { id: "f2", sheet: "sheet01", name: "Qty", kind: "number", position: 1, column: "c1" },
          { id: "f3", sheet: "sheet01", name: "Double", kind: "formula", position: 2, column: "c2" },
        ],
      },
    ]),
  );
  const state: State = { rows: fixtureRows(), charts: [] };
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/rows", (route) =>
    json(route, 200, state.rows),
  );
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/charts", (route) => {
    if (route.request().method() === "POST") {
      const body = route.request().postDataJSON() as Omit<StoredChart, "id" | "sheet">;
      writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body });
      const created: StoredChart = { ...body, id: `chart${state.charts.length + 1}`, sheet: "sheet01" };
      state.charts.push(created);
      return json(route, 200, created);
    }
    return json(route, 200, state.charts);
  });
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/charts/*", (route) => {
    const id = new URL(route.request().url()).pathname.split("/").pop() ?? "";
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: null });
    state.charts = state.charts.filter((chart) => chart.id !== id);
    return json(route, 200, { ok: true });
  });
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/cells", (route) => {
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: route.request().postDataJSON() });
    return json(route, 200, { ok: true });
  });
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/styles", (route) => {
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: route.request().postDataJSON() });
    return json(route, 200, { ok: true });
  });
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/merges/set", (route) => {
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: route.request().postDataJSON() });
    return json(route, 200, { ok: true });
  });
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/merges/clear", (route) => {
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: route.request().postDataJSON() });
    return json(route, 200, { ok: true });
  });
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/rows/shift", (route) => {
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: route.request().postDataJSON() });
    return json(route, 200, { ok: true, row: 2 });
  });
  await page.goto(`${origin}/sheets`);
  return { page, context, errors, writes, state };
}

await check("the Sheets page opens in the admin shell", async () => {
  const { page, context, errors } = await open();
  await page.getByText("LosOS Sheets", { exact: true }).first().waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await check("a 200 workbooks answer that is not a list renders the empty state", async () => {
  const context = await browser.newContext({ viewport: { width: 1440, height: 1000 }, locale: "en-US" });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await shellRoutes(page);
  // The service answered a list before; a malformed 200 body must read as no workbooks.
  await page.route("**/sheets/api/workbooks", (route) => json(route, 200, { workbooks: [] }));
  await page.goto(`${origin}/sheets`);
  await page.getByText("No workbook yet. Create one or import an Excel file.").waitFor();
  assert.equal(await page.locator('[role="alert"]').count(), 0, "a malformed list must not raise an error banner");
  assert.deepEqual(errors, []);
  await context.close();
});

await check("grid values and the wasm MDX sanitizer are drawn", async () => {
  const { page, context, errors } = await open();
  await page.getByRole("button", { name: "Budget" }).waitFor();
  await page.getByText("Rich", { exact: true }).first().waitFor();
  // The bundle's own module script is expected; only MDX-supplied script
  // text would be a failure.
  const hostile = await page
    .locator("script")
    .evaluateAll((nodes) => nodes.filter((n) => n.textContent?.includes("alert(1)")).length);
  assert.equal(hostile, 0, "an MDX script element reached the page");
  assert.equal(await page.getByLabel("Qty 2").inputValue(), "4");
  assert.equal(await page.getByLabel("Double 2").inputValue(), "8");
  assert.deepEqual(errors, []);
  await context.close();
});

await check("Cloud's files bar makes a workbook and opens it in Sheets", async () => {
  const context = await browser.newContext({ viewport: { width: 1440, height: 1000 }, locale: "en-US" });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await shellRoutes(page);
  await page.route("**/cloud/api/**", (route) => {
    const p = new URL(route.request().url()).pathname;
    if (p === "/cloud/api/me") return json(route, 200, { login: "matus", name: "Matus", email: "", used: 1e9, free: 9e9, product: "LosOS Cloud" });
    if (p.startsWith("/cloud/api/files")) return json(route, 200, { folder: { id: 1, path: "", name: "", dir: true }, entries: [] });
    return json(route, 200, {});
  });
  const created: string[] = [];
  await page.route("**/sheets/api/workbooks", (route) => {
    if (route.request().method() === "POST") {
      created.push((route.request().postDataJSON() as { name: string }).name);
      return json(route, 201, { id: "made01", name: "Untitled workbook" });
    }
    return json(route, 200, [{ id: "made01", name: "Untitled workbook" }]);
  });
  await page.route("**/sheets/api/workbooks/made01/sheets", (route) => json(route, 200, []));
  await page.goto(`${origin}/cloud/files`);
  for (const what of ["menu", "workbook"]) await page.locator(`[data-new=${what}]`).click();
  await page.waitForURL(/\/sheets\?workbook=made01$/);
  assert.deepEqual(created, ["Untitled workbook"]);
  await page.getByTestId("sheets-workbook").getByText("Untitled workbook").waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await check("unified search finds the Sheets page and a workbook by name", async () => {
  const { page, context, errors } = await open();
  await page.getByTestId("sheets-toolbar").waitFor();
  await page.getByRole("heading", { name: "LosOS Sheets" }).first().click();
  const search = page.getByRole("combobox", { name: /^Search pages/ });
  await page.keyboard.press("Control+Shift+P");
  await search.waitFor();
  await search.fill("Sheets");
  const sheetPage = page.locator('[role="option"][data-group="pages"]', { hasText: "LosOS Sheets" });
  await sheetPage.waitFor();
  await sheetPage.click();
  await page.waitForURL(/\/sheets$/);
  await page.keyboard.press("Control+Shift+P");
  await search.waitFor();
  await search.fill("Budget");
  const book = page.locator('[role="option"][data-group="workbooks"]', { hasText: "Budget" });
  await book.waitFor();
  await book.click();
  await page.waitForURL(/\/sheets\?workbook=demo01$/);
  assert.deepEqual(errors, []);
  await context.close();
});

await check("one ribbon tab strip replaces the spreadsheet menu bar", async () => {
  const { page, context, errors } = await open();
  assert.equal(await page.getByTestId("sheets-menubar").count(), 0, "the separate menu bar must be gone");
  const strip = page.getByRole("tablist", { name: "Spreadsheet ribbon" });
  await strip.waitFor();
  for (const name of ["File", "Home", "Edit", "Insert", "Format", "Data", "View", "Help"]) {
    await strip.getByRole("tab", { name, exact: true }).waitFor();
  }
  const panel = page.getByRole("tabpanel");
  await panel.waitFor();
  // Every old menu's commands have a panel behind a tab now.
  await strip.getByRole("tab", { name: "File" }).click();
  await panel.getByRole("button", { name: "New workbook" }).waitFor();
  await panel.getByRole("button", { name: "Export CSV" }).waitFor();
  await strip.getByRole("tab", { name: "Edit" }).click();
  await panel.getByRole("button", { name: "Undo" }).waitFor();
  await panel.getByRole("button", { name: "Edit MDX" }).waitFor();
  await strip.getByRole("tab", { name: "Data" }).click();
  await panel.getByRole("button", { name: "Sort A → Z" }).waitFor();
  await panel.getByRole("button", { name: "Filter by value" }).waitFor();
  await panel.getByRole("button", { name: "Show all rows" }).waitFor();
  await strip.getByRole("tab", { name: "Help" }).click();
  await panel.getByRole("button", { name: "Sheets handbook" }).waitFor();
  await strip.getByRole("tab", { name: "Home" }).click();
  await page.keyboard.press("ArrowRight");
  assert.equal(await strip.getByRole("tab", { name: "Edit" }).getAttribute("aria-selected"), "true", "ArrowRight did not switch tabs");
  assert.deepEqual(errors, []);
  await context.close();
});

await check("the Data ribbon sorts and filters the grid", async () => {
  const { page, context, errors, writes } = await open();
  await page.getByLabel("Qty 2").waitFor();
  await page.getByLabel("Qty 2").click();
  await page.getByLabel("Qty 3").click({ modifiers: ["Shift"] });
  await page.getByRole("tablist", { name: "Spreadsheet ribbon" }).getByRole("tab", { name: "Data" }).click();
  await page.getByRole("button", { name: "Sort A → Z" }).click();
  await page.waitForTimeout(150);
  const cells = writes.filter((w) => w.path.endsWith("/cells"));
  assert.equal(cells.length >= 2, true, "sorting must write the reordered cells");
  assert.deepEqual((cells[0]?.body as { value: unknown }).value, 2);
  const dataPanel = page.getByRole("tabpanel");
  page.once("dialog", (dialog) => void dialog.accept("Rich"));
  await dataPanel.getByRole("button", { name: "Filter by value" }).click();
  assert.equal(await page.getByLabel("Qty 3").count(), 0, "the filter did not hide the other row");
  await dataPanel.getByRole("button", { name: "Show all rows" }).click();
  await page.getByLabel("Qty 3").waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await check("arrow keys move the active cell and a range shows aggregates", async () => {
  const { page, context, errors } = await open();
  await page.getByLabel("Qty 2").waitFor();
  const name = page.getByTestId("sheets-name-box");
  await page.getByTestId("sheets-grid").focus();
  const before = await name.inputValue();
  await page.keyboard.press("ArrowDown");
  assert.equal((await name.inputValue()) !== before, true, "ArrowDown did not move the active cell");
  await page.keyboard.press("ArrowRight");
  assert.equal(/^B\d+$/.test(await name.inputValue()), true, "ArrowRight did not move across columns");
  await page.getByLabel("Qty 2").click();
  await page.getByLabel("Double 2").click({ modifiers: ["Shift"] });
  const status = await page.locator('span[role="status"]').last().innerText();
  assert.equal(status.includes("Sum: 12"), true, `aggregate missing from ${status}`);
  assert.equal(status.includes("Count: 2"), true, `count missing from ${status}`);
  assert.deepEqual(errors, []);
  await context.close();
});

await check("editing commits a write and undo restores the old value", async () => {
  const { page, context, errors, writes } = await open();
  const qty = page.getByLabel("Qty 2");
  await qty.waitFor();
  await qty.fill("9");
  await qty.press("Enter");
  await page.waitForFunction(() => document.querySelectorAll('[data-slot="button"]').length > 0);
  await page.getByRole("button", { name: "Undo" }).click();
  await page.waitForTimeout(150);
  const cells = writes.filter((w) => w.path.endsWith("/cells"));
  assert.equal(cells.length >= 2, true, "the edit and the undo must both write a cell");
  assert.deepEqual((cells[0]?.body as { value: unknown }).value, 9);
  assert.deepEqual((cells[cells.length - 1]?.body as { value: unknown }).value, 4);
  assert.deepEqual(errors, []);
  await context.close();
});

await check("formatting writes persisted styles through the API", async () => {
  const { page, context, errors, writes } = await open();
  await page.getByRole("tab", { name: "Format" }).click();
  await page.getByRole("button", { name: "Bold" }).click();
  await page.waitForTimeout(150);
  const styles = writes.filter((w) => w.path.endsWith("/styles"));
  assert.equal(styles.length, 1, "one style batch should be written");
  const changes = (styles[0]?.body as { changes: { row: number; field: string; style: { bold: boolean } }[] }).changes;
  assert.equal(changes[0]?.style.bold, true);
  assert.deepEqual(errors, []);
  await context.close();
});

await check("font family and size are written with the cell's style", async () => {
  const { page, context, errors, writes } = await open();
  await page.getByLabel("Qty 2").waitFor();
  await page.getByRole("tab", { name: "Format" }).click();
  for (const [id, value] of [["sheets-font", "mono"], ["sheets-font-size", "16"]] as const) {
    await page.getByTestId(id).selectOption(value);
    await page.locator(`[data-testid="${id}"] option[value="${value}"]:checked`).waitFor({ state: "attached" });
  }
  const styles = writes.filter((w) => w.path.endsWith("/styles"));
  assert.equal(styles.length >= 2, true, "both font controls must write a style");
  const last = (styles[styles.length - 1]?.body as { changes: { style: Record<string, unknown> }[] }).changes[0]?.style;
  assert.deepEqual([last?.fontFamily, last?.fontSize], ["mono", 16]);
  assert.deepEqual(errors, []);
  await context.close();
});

await check("row insert and the confirmed row delete reach the service", async () => {
  const { page, context, errors, writes } = await open();
  await page.getByLabel("Qty 2").waitFor();
  await page.getByRole("tab", { name: "Insert" }).click();
  await page.locator('[data-action="insert-row-above"]').click();
  await page.waitForTimeout(150);
  const shifts = writes.filter((w) => w.path.endsWith("/rows/shift"));
  assert.equal(shifts.length >= 1, true, "insert row must call the shift endpoint");
  assert.deepEqual((shifts[0]?.body as { direction: string }).direction, "insert");
  await page.getByRole("tab", { name: "Home" }).click();
  await page.locator('[data-action="delete-row"]').click();
  await page.getByText(/Delete row \d+\?/).waitFor();
  await page.locator("dialog").getByRole("button", { name: "Delete", exact: true }).click();
  await page.waitForTimeout(150);
  const after = writes.filter((w) => w.path.endsWith("/rows/shift"));
  assert.equal(after.length >= 2, true, "confirmed delete row must call the shift endpoint");
  assert.deepEqual((after[after.length - 1]?.body as { direction: string }).direction, "delete");
  assert.deepEqual(errors, []);
  await context.close();
});

await check("dragging the fill handle copies the active cell", async () => {
  const { page, context, errors, writes } = await open();
  await page.getByLabel("Qty 2").click();
  const handle = page.locator('[data-action="fill-handle"]');
  await handle.hover();
  await page.mouse.down();
  await page.getByLabel("Qty 3").hover();
  await page.mouse.up();
  await page.waitForTimeout(150);
  const cells = writes.filter((w) => w.path.endsWith("/cells"));
  assert.equal(cells.some((w) => (w.body as { row: number }).row === 3), true, "the filled cell was not written");
  assert.deepEqual(errors, []);
  await context.close();
});

await check("a rich MDX cell uses the shared renderer and stays inert", async () => {
  const { page, context, errors } = await open();
  const cell = page.getByTestId("sheets-mdx").last();
  await cell.locator("li").first().waitFor();
  assert.equal((await cell.locator("li").count()) >= 2, true, "allowlisted list items did not render");
  assert.equal(await cell.locator("[onerror]").count(), 0, "an event handler reached the DOM");
  assert.equal(await cell.locator('a[href^="javascript:"]').count(), 0, "a javascript: link reached the DOM");
  const hostile = await page
    .locator("script")
    .evaluateAll((nodes) => nodes.filter((n) => n.textContent?.includes("alert(1)")).length);
  assert.equal(hostile, 0, "MDX supplied a script element");
  assert.deepEqual(errors, []);
  await context.close();
});

await check("merging a selected range writes a bounded merge", async () => {
  const { page, context, errors, writes } = await open();
  await page.getByLabel("Qty 2").waitFor();
  await page.getByLabel("Double 2").click();
  await page.getByLabel("Qty 2").click({ modifiers: ["Shift"] });
  await page.getByRole("tab", { name: "Format" }).click();
  await page.locator('[data-action="merge-cells"]').click();
  await page.waitForTimeout(150);
  const merges = writes.filter((w) => w.path.endsWith("/merges/set"));
  assert.equal(merges.length, 1, "merge was not written");
  const body = merges[0]?.body as { row: number; field: string; rowspan: number; colspan: number };
  assert.deepEqual(body.row, 2);
  assert.deepEqual(body.rowspan, 1);
  assert.deepEqual(body.colspan, 2);
  assert.deepEqual(errors, []);
  await context.close();
});

/** Selects B2:C3 through the grid and inserts a chart from the ribbon. */
async function insertChart(page: import("playwright").Page, type: string, title: string) {
  await page.getByLabel("Qty 2").click();
  await page.getByLabel("Double 3").click({ modifiers: ["Shift"] });
  await page.getByRole("tab", { name: "Insert" }).click();
  await page.locator('[data-action="chart"]').click();
  await page.getByTestId("sheets-chart-type").selectOption(type);
  await page.getByTestId("sheets-chart-title").fill(title);
  await page.getByRole("dialog").getByRole("button", { name: "Insert chart" }).click();
}

await check("the Insert ribbon adds a chart backed by the selected range", async () => {
  const { page, context, errors, writes, state } = await open();
  await insertChart(page, "bar", "Qty by row");
  const figure = page.locator("[data-chart-id]");
  await figure.waitFor();
  const svg = figure.locator("svg[data-chart]");
  assert.equal(await svg.getAttribute("data-chart"), "bar");
  assert.equal((await svg.getAttribute("aria-label"))?.includes("Qty by row"), true);
  assert.equal((await svg.locator("rect").count()) >= 2, true, "the series did not draw bars");
  const posted = writes.filter((w) => w.path.endsWith("/charts") && w.method === "POST");
  assert.equal(posted.length, 1, "one chart definition must be written");
  const body = posted[0]?.body as StoredChart;
  assert.deepEqual(body.type, "bar");
  assert.deepEqual(body.range, { startRow: 2, endRow: 3, fields: ["f2", "f3"] });
  assert.deepEqual(body.title, "Qty by row");
  assert.equal(state.charts.length, 1);
  assert.deepEqual(errors, []);
  await context.close();
});

await check("a chart follows live cell values and animates unless motion is reduced", async () => {
  const { page, context, errors, state } = await open();
  await insertChart(page, "bar", "Live");
  const svg = page.locator("[data-chart-id] svg[data-chart]");
  await svg.waitFor();
  const before = await svg.getAttribute("data-chart-signature");
  const animation = await page.locator("[data-chart-anim]").evaluate((node) => getComputedStyle(node).animationName);
  assert.equal(animation === "none" || animation === "", false, "the chart did not animate on appearance");
  await page.emulateMedia({ reducedMotion: "reduce" });
  const reduced = await page.locator("[data-chart-anim]").evaluate((node) => getComputedStyle(node).animationName);
  assert.equal(reduced, "none", "reduced motion did not stop the chart animation");
  await page.emulateMedia({ reducedMotion: "no-preference" });

  // The service's row view changes under the chart; the next grid reload
  // must redraw without re-inserting the chart definition.
  const rows = state.rows as { _row: number; cells: Record<string, { raw: unknown; value: unknown }> }[];
  rows.find((row) => row._row === 2)!.cells["c1"] = { raw: 9, value: 9 };
  rows.find((row) => row._row === 2)!.cells["c2"] = { raw: 18, value: 18 };
  await page.getByLabel("Qty 2").fill("9");
  await page.getByLabel("Qty 2").press("Enter");
  await page.waitForFunction((previous) => {
    const node = document.querySelector("[data-chart-id] svg[data-chart]");
    const titles = [...document.querySelectorAll("[data-chart-id] svg[data-chart] title")].map((title) => title.textContent ?? "");
    return node !== null
      && node.getAttribute("data-chart-signature") !== previous
      && titles.some((text) => text.includes("18"));
  }, before);
  const after = await svg.getAttribute("data-chart-signature");
  assert.equal(after !== before, true, "the chart did not redraw after the edit");
  assert.equal(state.charts.length, 1, "an edit must not rewrite the chart definition");
  assert.deepEqual(errors, []);
  await context.close();
});

await check("a pie chart draws one slice per value and can be removed", async () => {
  const { page, context, errors, writes, state } = await open();
  await insertChart(page, "pie", "Split");
  const figure = page.locator("[data-chart-id]");
  await figure.waitFor();
  assert.equal(await figure.locator("svg[data-chart] path").count(), 2, "the pie needs two slices");
  await figure.getByRole("button", { name: /Remove chart/ }).click();
  await page.waitForTimeout(150);
  assert.equal(state.charts.length, 0);
  const deleted = writes.filter((w) => w.method === "DELETE" && w.path.includes("/charts/"));
  assert.equal(deleted.length, 1, "removing a chart must call the service");
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await closeServer();
finish();
