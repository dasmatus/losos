/* The empty columns and rows of a sheet are only on the page: looking at them
 * writes nothing, and the first write to one makes it.
 *
 *   bun tests/sheets-empty.browser.ts */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { launch, runner } from "./harness.ts";
import { type Row, Service, sheetsPage } from "./sheets-service.ts";

const browser = await launch();
const { open, close } = await sheetsPage(browser);
const { check, finish } = runner();

const bread = (): Row[] => [{ _row: 1, cells: { c0: { raw: "Bread", value: "Bread" } } }];
const sheet = () => new Service([["Item", "text"]], bread());

const nameBox = (page: Page) => page.getByTestId("sheets-name-box");
const chosen = (page: Page) => page.locator('[data-cell][aria-selected="true"]');

async function goTo(page: Page, address: string): Promise<void> {
  await nameBox(page).fill(address);
  await nameBox(page).press("Enter");
  await page.waitForFunction((at) => document.querySelector<HTMLInputElement>('[data-testid="sheets-name-box"]')!.value === at, address);
}

async function until(done: () => boolean, what: string): Promise<void> {
  for (let tries = 0; !done() && tries < 100; tries++) await Bun.sleep(30);
  assert.equal(done(), true, what);
}

/** Puts text on the clipboard event the browser would send. */
const paste = (page: Page, text: string) =>
  chosen(page).evaluate((cell, given) => {
    const data = new DataTransfer();
    data.setData("text/plain", given);
    cell.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
  }, text);

await check("looking around writes nothing", async () => {
  const service = sheet();
  const { page, errors } = await open(service);
  const letters = await page.locator("thead th").allInnerTexts();
  assert.equal(letters[2], "B");
  await goTo(page, "Z60");
  await page.locator("thead th", { hasText: /^Z$/ }).waitFor();
  await page.keyboard.press("ArrowRight");
  assert.equal(await nameBox(page).inputValue(), "AA60");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Delete");
  await page.getByTestId("sheets-grid").evaluate((grid) => grid.scrollTo(0, 100_000));
  await page.waitForTimeout(200);
  assert.deepEqual(service.sent, []);
  assert.equal(service.fields.length, 1);
  assert.deepEqual(errors, []);
  await page.close();
});

await check("the first value in Z makes that column, and undo takes the value back", async () => {
  const service = sheet();
  const { page, errors } = await open(service);
  await goTo(page, "Z7");
  await page.keyboard.type("42");
  await page.keyboard.press("Enter");
  assert.equal(await nameBox(page).inputValue(), "Z8");
  await until(() => service.sent.length === 1, "the value was not sent");
  const { columns, cells } = service.sent[0]!.body;
  assert.equal(columns![0]!.position, 25);
  assert.deepEqual(cells, [{ row: 7, field: columns![0]!.id, value: 42 }]);
  assert.equal(service.fields.length, 2, "no column in between is made");
  await goTo(page, "Z7");
  await page.getByRole("button", { name: "Undo" }).click();
  await until(() => service.sent.length === 2, "undo was not sent");
  assert.equal(service.value(7, 25), null);
  await page.getByRole("button", { name: "Redo" }).click();
  await until(() => service.value(7, 25) === 42, "redo was not sent");
  assert.deepEqual(errors, []);
  await page.close();
});

await check("a column somebody else made first takes the value too", async () => {
  const service = sheet();
  const { page, errors } = await open(service);
  await goTo(page, "C2");
  service.make("theirs", 2);
  await page.keyboard.type("mine");
  await page.keyboard.press("Enter");
  await until(() => service.value(2, 2) === "mine", "the value is lost");
  await page.locator('[data-cell="2:theirs"]').waitFor();
  assert.equal(await page.locator('[data-cell="2:theirs"] input').inputValue(), "mine");
  assert.equal(await nameBox(page).inputValue(), "C3", "the cursor lost its cell");
  await page.keyboard.type("next");
  await page.keyboard.press("Enter");
  await until(() => service.value(3, 2) === "next", "the next value is lost");
  assert.deepEqual(errors, []);
  await page.close();
});

await check("a refused write says why and keeps what was typed", async () => {
  const service = sheet();
  const { page } = await open(service);
  await goTo(page, "D2");
  service.refusing = "the disk is full";
  await page.keyboard.type("keep me");
  await page.keyboard.press("Enter");
  await page.getByRole("alert").filter({ hasText: "the disk is full" }).waitFor();
  assert.equal(service.fields.length, 1);
  const cell = page.locator('[data-cell^="2:"]').nth(3);
  assert.equal(await cell.locator("input").inputValue(), "keep me");
  service.refusing = null;
  await cell.locator("input").press("Enter");
  await until(() => service.value(2, 3) === "keep me", "the text was not saved again");
  await page.close();
});

await check("a formula typed into an empty column opens the editor and is kept", async () => {
  const service = sheet();
  const { page, errors } = await open(service);
  await goTo(page, "B1");
  await page.keyboard.type("=1+2", { delay: 20 });
  await page.keyboard.press("Enter");
  await until(() => service.value(1, 1) === "=1+2", `the formula was not saved: ${JSON.stringify(service.sent)}`);
  await goTo(page, "B2");
  const bar = page.getByRole("textbox", { name: "Formula" });
  await bar.click();
  await page.keyboard.type("=3+4", { delay: 20 });
  await page.keyboard.press("Enter");
  await until(() => service.value(2, 1) === "=3+4", `the bar's formula was not saved: ${JSON.stringify(service.sent)}`);
  assert.deepEqual(errors, []);
  await page.close();
});

await check("paste goes past the last column and row, and blanks make nothing", async () => {
  const service = sheet();
  const { page, errors } = await open(service);
  await goTo(page, "Y100");
  await paste(page, "1\t2\t\t4\t5\t6\t7\n8\t\t\t\t\t\t9\n");
  await until(() => service.sent.length === 1, "the paste was not sent");
  assert.equal(service.sent[0]!.body.cells!.length, 8);
  assert.equal(service.value(101, 30), 9);
  assert.equal(service.fields.some((field) => field.position === 26), false, "a blank made a column");
  await page.getByRole("button", { name: "Undo" }).click();
  await until(() => service.value(101, 30) === null, "the paste was not undone");
  assert.deepEqual(errors, []);
  await page.close();
});

await check("the fill handle fills empty columns and rows", async () => {
  const service = sheet();
  const { page, errors } = await open(service);
  await page.locator('[data-cell="1:f0"]').click();
  await page.locator('[data-action="fill-handle"]').hover();
  await page.mouse.down();
  await page.locator('[data-cell^="3:"]').nth(2).hover();
  await page.mouse.up();
  await until(() => service.sent.length === 1, "the fill was not sent");
  assert.equal(service.sent[0]!.body.cells!.length, 8);
  assert.equal(service.value(3, 2), "Bread");
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await close();
finish();
