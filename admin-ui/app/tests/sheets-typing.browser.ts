/* Typing on in Sheets while the save before it is still being read back: the
 * sheet is read again after every save, and that must not take the cell, the
 * cursor or the text of whoever types on.
 *
 *   bun tests/sheets-typing.browser.ts */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { json } from './paper-cloud.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const column = (id: string, name: string, kind: string, position: number) => ({ id, sheet: 's1', name, kind, position, column: `c${position}` });
const fields = [column('f0', 'Item', 'text', 0), column('f1', 'Total', 'formula', 1)];
const row = (index: number, item: string) => ({ _row: index, cells: { c0: { raw: item, value: item }, c1: { raw: '=1+1', value: 2 } } });

interface Saved {
  row: number;
  field: string;
  value: unknown;
}

/** A sheet whose rows, once something is saved, wait for `answer`. */
async function sheet() {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'en-US' });
  page.setDefaultTimeout(10_000);
  await shellRoutes(page);
  const saved: Saved[] = [];
  const asked = Promise.withResolvers<void>();
  const held = Promise.withResolvers<void>();
  const route = (path: string, body: unknown) => page.route(`**/sheets/api/workbooks${path}`, (request) => json(request, 200, body));
  await route('', [{ id: 'w1', name: 'Budget' }]);
  await route('/w1/sheets', [{ id: 's1', name: 'Data', fields }]);
  await route('/w1/sheets/s1/charts', []);
  await page.route('**/sheets/api/workbooks/w1/sheets/s1/rows', async (request) => {
    if (saved.length > 0) {
      asked.resolve();
      await held.promise;
    }
    await json(request, 200, [row(1, 'Bread'), row(2, 'Milk'), row(3, 'Salt')]);
  });
  await page.route('**/sheets/api/workbooks/w1/sheets/s1/cells/many', (request) => {
    saved.push(...(request.request().postDataJSON() as { cells: Saved[] }).cells);
    return json(request, 200, { ok: true });
  });
  await page.goto(`${origin}/sheets`);
  await page.locator('[data-cell="1:f0"]').waitFor();
  await page.waitForLoadState('networkidle');
  /** Lets the rows through, and waits until the page has drawn them. */
  const answer = async () => {
    await asked.promise;
    const read = page.waitForResponse('**/sheets/s1/rows');
    held.resolve();
    await (await read).finished();
    await page.waitForTimeout(200);
  };
  return { page, saved, answer };
}

async function until(saved: Saved[], count: number): Promise<void> {
  for (let tries = 0; saved.length < count && tries < 100; tries += 1) await Bun.sleep(50);
}

/** The cell the keyboard writes to. */
const chosen = (page: Page, cell: string) => page.locator(`[data-cell="${cell}"][aria-selected=true]`).waitFor();

for (const [name, field, first, second] of [
  ['text', 'f0', 'Rye', 'Oats'],
  ['a formula', 'f1', '=2+2', '=3+3'],
] as const) {
  await check(`${name} typed while the save before it is read back stays in its cell`, async () => {
    const { page, saved, answer } = await sheet();
    await page.locator(`[data-cell="1:${field}"]`).click();
    await page.keyboard.press('Escape');
    await page.locator(`[data-cell="1:${field}"][aria-selected=true]`).focus();
    await page.keyboard.type(first, { delay: 30 });
    await page.keyboard.press('Enter');
    await until(saved, 1);
    await chosen(page, `2:${field}`);
    await page.keyboard.type(second.slice(0, 2), { delay: 30 });
    await answer();
    await chosen(page, `2:${field}`);
    await page.keyboard.type(second.slice(2), { delay: 30 });
    await page.keyboard.press('Enter');
    await until(saved, 2);
    const parts = saved.map(({ row: index, field: id, value }) => [index, id, value]);
    assert.deepEqual(parts, [[1, field, first], [2, field, second]]);
    await page.close();
  });
}

await check('a key pressed right after Escape is not lost, however busy the page is', async () => {
  const { page } = await sheet();
  await page.locator('[data-cell="1:f1"]').click();
  await page.locator('[data-cell="1:f1"] .cm-content').waitFor();
  // Both keys in one turn of the page, as when it falls behind the keyboard.
  await page.evaluate(() => {
    const cell = document.querySelector<HTMLElement>('[data-cell="1:f1"]')!;
    const press = (on: Element, key: string) => on.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, composed: true }));
    press(cell.querySelector('[data-code-line]')!.shadowRoot!.querySelector('.cm-content')!, 'Escape');
    cell.focus();
    press(cell, '=');
  });
  const editor = page.locator('[data-cell="1:f1"] .cm-content');
  await editor.waitFor();
  assert.equal(await editor.textContent(), '=');
  await page.close();
});

await browser.close();
await close();
finish();
