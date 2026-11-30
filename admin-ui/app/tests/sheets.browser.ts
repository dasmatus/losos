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
interface Context {
  page: import("playwright").Page;
  context: import("playwright").BrowserContext;
  errors: string[];
  writes: Write[];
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
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/rows", (route) =>
    json(route, 200, [
      {
        _row: 2,
        cells: {
          c0: { raw: "# Rich\n\n<script>alert(1)</script>\nText", value: "# Rich\n\n<script>alert(1)</script>\nText" },
          c1: { raw: 4, value: 4 },
          c2: { raw: "=c1*2", value: 8 },
        },
      },
    ]),
  );
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/cells", (route) => {
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: route.request().postDataJSON() });
    return json(route, 200, { ok: true });
  });
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/styles", (route) => {
    writes.push({ path: new URL(route.request().url()).pathname, method: route.request().method(), body: route.request().postDataJSON() });
    return json(route, 200, { ok: true });
  });
  await page.goto(`${origin}/sheets`);
  return { page, context, errors, writes };
}

await check("the Sheets page opens in the admin shell", async () => {
  const { page, context, errors } = await open();
  await page.getByText("LosOS Sheets", { exact: true }).first().waitFor();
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
  await page.getByRole("button", { name: "New workbook" }).click();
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

await check("the menu bar exposes only commands the app can run", async () => {
  const { page, context, errors } = await open();
  const bar = page.getByTestId("sheets-menubar");
  await bar.waitFor();
  await bar.getByRole("menuitem", { name: "File" }).click();
  await page.getByRole("menuitem", { name: "New workbook" }).waitFor();
  await page.getByRole("menuitem", { name: "Export CSV" }).waitFor();
  await page.keyboard.press("Escape");
  await bar.getByRole("menuitem", { name: "Format" }).click();
  await page.getByRole("menuitem", { name: "Bold" }).waitFor();
  await page.keyboard.press("Escape");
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
  await page.getByRole("button", { name: "Bold" }).click();
  await page.waitForTimeout(150);
  const styles = writes.filter((w) => w.path.endsWith("/styles"));
  assert.equal(styles.length, 1, "one style batch should be written");
  const changes = (styles[0]?.body as { changes: { row: number; field: string; style: { bold: boolean } }[] }).changes;
  assert.equal(changes[0]?.style.bold, true);
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await closeServer();
finish();
