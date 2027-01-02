/* LosOS Diagrams: which way an arrow points. The bar over a picked arrow
 * gives it a head at both ends, the properties panel says the same, one
 * undo takes it back, and the saved file and the SVG picture keep it. An
 * arrow that bends past its cards is whole in the picture. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { type CanvasDoc, at, card, download, edges, fresh, middle, openDiagrams, place } from './diagrams-page.ts';
import { launch, runner, serve, stash } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function heads(page: Page) {
  return page.locator('[data-testid=diagram] [data-edge] .dg-head');
}

async function headsAre(page: Page, count: number) {
  await page.waitForFunction((n) => document.querySelectorAll('[data-testid=diagram] [data-edge] .dg-head').length === n, count);
}

/** Two cards one above the other, joined by the bar's arrow. */
async function joined(page: Page) {
  await fresh(page);
  await place(page, 'tool-text', 400, 200, 'Cache');
  await place(page, 'tool-text', 400, 480, 'Database');
  const first = await middle(page, 'Cache');
  await page.mouse.click(first.x, first.y);
  const second = await middle(page, 'Database');
  await page.keyboard.down('Shift');
  await page.mouse.click(second.x, second.y);
  await page.keyboard.up('Shift');
  await bar(page).getByRole('button', { name: 'Connect with an arrow' }).click();
  await edges(page).waitFor({ state: 'attached' });
}

function bar(page: Page) {
  return page.locator('[data-slot=quick-actions]');
}

async function point(page: Page, way: string) {
  await bar(page).getByRole('button', { name: 'Direction' }).click();
  await page.getByRole('menuitemradio', { name: way }).click();
}

await check('the bar points an arrow both ways, and the panel, undo and the files agree', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await joined(page);
  await headsAre(page, 1);
  await point(page, 'Both ways');
  await headsAre(page, 2);
  const [far, near] = [(await heads(page).nth(0).boundingBox())!, (await heads(page).nth(1).boundingBox())!];
  assert.ok(Math.abs(far.y - near.y) > 100, 'one head at each end');
  assert.strictEqual(await page.getByTestId('properties').getByLabel('Direction').inputValue(), 'both');

  const file = await download(page, 'file-download');
  const doc = JSON.parse(await Bun.file(file.path).text()) as CanvasDoc;
  assert.strictEqual(doc.edges[0]!['fromEnd'], 'arrow');
  assert.notStrictEqual(doc.edges[0]!['toEnd'], 'none');
  const picture = await download(page, 'file-svg');
  const svg = await Bun.file(picture.path).text();
  assert.strictEqual(svg.match(/rotate\(/g)?.length, 2, 'the picture has both heads');

  await page.getByTestId('undo').click();
  await headsAre(page, 1);
  await clean();
});

await check('backward, no heads and forward again, and no direction for cards alone', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await joined(page);
  await point(page, 'Backward');
  await headsAre(page, 1);
  const top = (await card(page, 'Cache').boundingBox())!;
  const tip = (await heads(page).boundingBox())!;
  assert.ok(tip.y - (top.y + top.height) < 30, 'the head is at the card the arrow left');
  await point(page, 'No arrowheads');
  await headsAre(page, 0);
  await point(page, 'Forward');
  await headsAre(page, 1);

  const empty = await at(page, 60, 600);
  await page.mouse.click(empty.x, empty.y);
  const first = await middle(page, 'Cache');
  await page.mouse.click(first.x, first.y);
  await bar(page).getByRole('button', { name: 'Duplicate' }).waitFor();
  assert.strictEqual(await bar(page).getByRole('button', { name: 'Direction' }).count(), 0);
  await clean();
});

/** Two cards side by side, joined under them by a curve that bends lower. */
function looped() {
  return {
    nodes: [
      { id: 'a', type: 'text', text: 'KV cache', x: 0, y: 0, width: 250, height: 60 },
      { id: 'b', type: 'text', text: 'Object storage', x: 600, y: 0, width: 250, height: 60 },
    ],
    edges: [{ id: 'e', fromNode: 'a', fromSide: 'bottom', fromEnd: 'arrow', toNode: 'b', toSide: 'bottom', label: 'copied' }],
  };
}

await check('an arrow that bends below the lowest card is whole in the picture and on the screen', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await page.getByTestId('open-file').setInputFiles(await stash('looped.canvas', JSON.stringify(looped())));
  await card(page, 'KV cache').waitFor();
  const picture = await download(page, 'file-svg');
  const svg = await Bun.file(picture.path).text();
  const [, top, height] = svg.match(/viewBox="\S+ (\S+) \S+ (\S+)"/)!.map(Number);
  // Half the way down to the curve's handles, 260 points under the cards.
  const lowest = 60 + 0.75 * 260;
  assert.ok(top! + height! > lowest + 20, `the picture ends at ${top! + height!}, the arrow at ${lowest}`);

  await page.keyboard.press('Shift+1');
  const wrap = (await page.getByTestId('diagram-wrap').boundingBox())!;
  const line = (await page.locator('.dg-edge-line').boundingBox())!;
  assert.ok(line.y + line.height < wrap.y + wrap.height, 'Shift+1 shows the whole arrow');
  await clean();
});

await browser.close();
closeServer();
finish();
