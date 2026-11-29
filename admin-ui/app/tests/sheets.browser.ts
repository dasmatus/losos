/* LosOS Sheets: the CSR page against a stubbed /sheets/api/. Checks that
 * the page opens in the shell, that the grid draws rows from the API, and
 * that MDX cells render through the wasm sanitizer with no script element.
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

interface Context {
  page: import("playwright").Page;
  context: import("playwright").BrowserContext;
  errors: string[];
}

async function open(): Promise<Context> {
  const context = await browser.newContext({ viewport: { width: 1440, height: 1000 }, locale: "en-US" });
  const page = await context.newPage();
  await shellRoutes(page);
  const errors: string[] = [];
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
  await page.route("**/sheets/api/workbooks/demo01/sheets/sheet01/cells", (route) =>
    json(route, 200, { ok: true }),
  );
  await page.goto(`${origin}/sheets`);
  return { page, context, errors };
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

await browser.close();
await closeServer();
finish();
