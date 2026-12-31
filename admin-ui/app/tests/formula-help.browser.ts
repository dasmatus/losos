/* Help where formulas are written: a cell and the bar of Sheets, the TeX of
 * an equation in Office, and the expressions of a widget made from a
 * reading. backend/formula-help-core and code-help-core hold the answers to
 * the languages in their own tests; this holds each field to the answers.
 *
 *   bun tests/formula-help.browser.ts */

import type { Locator, Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { json, paperCloud } from './paper-cloud.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

const list = (page: Page) => page.locator('.cm-tooltip-autocomplete');
const row = (page: Page, name: string): Locator =>
  list(page).locator('li').filter({ has: page.locator('.cm-completionLabel').getByText(name, { exact: true }) });
const line = (page: Page, name: string): Locator => page.locator(`[aria-label="${name}"].cm-content`);

/** Enter on what the list has chosen. A list that opened just now lets it
 *  pass, so that it never takes an Enter meant for the line. */
async function take(page: Page, name: string): Promise<void> {
  await row(page, name).waitFor();
  await page.waitForTimeout(150);
  await page.keyboard.press('Enter');
}

const column = (id: string, name: string, kind: string, position: number) => ({ id, sheet: 's1', name, kind, position, column: `c${position}` });
const fields = [column('f0', 'Item', 'text', 0), column('f1', 'Qty', 'number', 1), column('f2', 'Price', 'number', 2), column('f3', 'Total', 'formula', 3)];
const cells = (item: string, qty: number, price: number) => ({
  c0: { raw: item, value: item },
  c1: { raw: qty, value: qty },
  c2: { raw: price, value: price },
  c3: { raw: '=Qty*Price', value: qty * price },
});

interface Sheet {
  page: Page;
  /** The values of the cells the page saved. */
  saved: unknown[];
}

async function sheet(): Promise<Sheet> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'en-US' });
  page.setDefaultTimeout(10_000);
  await shellRoutes(page);
  const saved: unknown[] = [];
  const answer = (path: string, body: unknown) => page.route(`**/sheets/api/workbooks${path}`, (route) => json(route, 200, body));
  await answer('', [{ id: 'w1', name: 'Budget' }]);
  await answer('/w1/sheets', [{ id: 's1', name: 'Data', fields }]);
  await answer('/w1/sheets/s1/rows', [{ _row: 1, cells: cells('Bread', 2, 3) }, { _row: 2, cells: cells('Milk', 4, 1.5) }]);
  await answer('/w1/sheets/s1/charts', []);
  await page.route('**/sheets/api/workbooks/w1/sheets/s1/cells/many', (route) => {
    const sent = route.request().postDataJSON() as { cells: { value: unknown }[] };
    saved.push(...sent.cells.map((cell) => cell.value));
    return json(route, 200, { ok: true });
  });
  await page.goto(`${origin}/sheets`);
  await page.locator('[data-cell="1:f3"]').waitFor();
  // The editor is fetched beside the page.
  await page.waitForLoadState('networkidle');
  return { page, saved };
}

/** A save goes out after the page has moved on. */
async function until(saved: unknown[], count: number): Promise<void> {
  for (let tries = 0; saved.length < count && tries < 100; tries += 1) await Bun.sleep(50);
}

async function clear(page: Page): Promise<void> {
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Delete');
}

console.log('admin-ui formula help checks');

await check('a cell of formulas opens on its formula, offers the columns and saves on Enter', async () => {
  const { page, saved } = await sheet();
  await page.locator('[data-cell="1:f3"]').click();
  const cell = line(page, 'Total 1');
  await cell.waitFor();
  assert.equal(await cell.textContent(), '=Qty*Price');
  await clear(page);
  await page.keyboard.type('=SU', { delay: 15 });
  await take(page, 'SUM');
  // The cursor stands in the brackets, where the ranges are offered.
  await take(page, 'Qty1:Qty2');
  assert.equal(await cell.textContent(), '=SUM(Qty1:Qty2)');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Enter');
  await page.locator('[data-cell="2:f3"][aria-selected=true]').waitFor();
  await until(saved, 1);
  assert.deepEqual(saved, ['=SUM(Qty1:Qty2)']);
  await page.close();
});

await check('a word that is already whole needs one Enter, and Escape keeps the old formula', async () => {
  const { page, saved } = await sheet();
  await page.locator('[data-cell="1:f2"]').click();
  await page.keyboard.press('Tab');
  await page.keyboard.type('=Qty', { delay: 30 });
  await take(page, 'Qty');
  await page.locator('[data-cell="2:f3"][aria-selected=true]').waitFor();
  await until(saved, 1);
  assert.deepEqual(saved, ['=Qty']);
  await page.keyboard.type('=1', { delay: 30 });
  await list(page).waitFor({ state: 'detached' });
  await page.keyboard.press('Escape');
  await page.locator('[data-cell="2:f3"] input').waitFor();
  assert.equal(await page.locator('[data-cell="2:f3"] input').inputValue(), '6');
  assert.equal(saved.length, 1);
  await page.close();
});

await check('the formula bar marks a column the sheet does not have, and saves when it is left', async () => {
  const { page, saved } = await sheet();
  await page.locator('[data-cell="1:f3"]').click();
  const bar = line(page, 'Formula bar');
  await bar.click();
  await clear(page);
  await page.keyboard.type('=Weight*2', { delay: 15 });
  await page.locator('.cm-flaw').first().waitFor();
  assert.deepEqual(saved, []);
  await clear(page);
  await page.keyboard.type('=ROUND(', { delay: 15 });
  await page.locator('.cm-describe').getByText('ROUND').first().waitFor();
  await page.keyboard.type('Qty, 1');
  await page.locator('[data-testid=sheets-name-box]').click();
  await until(saved, 1);
  assert.deepEqual(saved, ['=ROUND(Qty, 1)']);
  await page.close();
});

await check('the TeX of an equation offers commands and environments', async () => {
  const { page, context, errors, room } = await openPaper('Physics.paper', '# Physics\n\n<Equation tex="x" />\n');
  await page.locator('[data-testid=paper-editor] math').first().click();
  const tex = line(page, 'Formula (TeX)');
  await tex.click();
  await clear(page);
  await page.keyboard.type('\\fra', { delay: 15 });
  await take(page, '\\frac');
  await page.keyboard.type('a');
  await page.keyboard.press('Tab');
  await page.keyboard.type('b');
  assert.equal(await tex.textContent(), '\\frac{a}{b}');
  await page.waitForTimeout(300);
  assert.match(room.text(), /\\frac\{a\}\{b\}/);
  await tex.click();
  await clear(page);
  await page.keyboard.type('\\begin{pm', { delay: 15 });
  await row(page, 'pmatrix').waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await check('an expression of a widget offers what its reading holds', async () => {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  page.setDefaultTimeout(10_000);
  await shellRoutes(page);
  await page.goto(`${origin}/`);
  await page.getByRole('button', { name: 'Add a widget' }).first().click();
  await page.getByRole('button', { name: 'Build one' }).click();
  await line(page, 'The figure').click();
  await clear(page);
  await page.keyboard.type('m.', { delay: 15 });
  await row(page, 'totalBytes').waitFor();
  await clear(page);
  await page.keyboard.type('stat.su', { delay: 15 });
  await row(page, 'sum').waitFor();
  await page.close();
});

closeRooms();
await browser.close();
await closeServer();
finish();
