/* LosOS Diagrams at /diagrams: the canvas and its editing. Cards written
 * in Markdown, the tool bar's cards and shapes, an arrow dragged out of a
 * card, undo and redo, a template, moving with snapping guides, resizing,
 * the properties panel and the layers, the chrome in Slovak and German,
 * the phone layout and the dark theme. Files, LosOS Cloud and live editing
 * are in diagrams-files.browser.ts and diagrams-live.browser.ts. */

import assert from './assert.ts';
import { at, card, drag, edges, fresh, middle, nodes, openDiagrams, place } from './diagrams-page.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const open = (o?: Parameters<typeof openDiagrams>[2]) => openDiagrams(browser, origin, o);

await check('opens on an empty canvas with no view switch left', async () => {
  const { page, clean } = await open();
  await fresh(page);
  assert.match(await page.title(), /LosOS Diagrams/);
  assert.strictEqual(await page.getByTestId('view-canvas').count(), 0, 'one view, the canvas');
  for (const id of ['top-bar', 'tool-bar', 'layers', 'properties']) await page.getByTestId(id).waitFor();
  await clean();
});

await check('a double-click writes a card, and its Markdown is drawn', async () => {
  const { page, clean } = await open();
  await fresh(page);
  const p = await at(page, 300, 260);
  await page.mouse.dblclick(p.x, p.y);
  await page.getByRole('textbox', { name: 'Card text, in Markdown' }).fill('# Launch plan\n\n- [x] film\n- [ ] post\n\n**Friday** at ==noon==');
  await page.keyboard.press('Escape');
  const body = card(page, 'Launch plan').locator('[data-node-body]');
  await body.locator('h1', { hasText: 'Launch plan' }).waitFor();
  assert.strictEqual(await body.locator('[data-done]').count(), 1, 'one task is done');
  assert.strictEqual(await body.locator('strong').innerText(), 'Friday');
  assert.strictEqual(await body.locator('mark').innerText(), 'noon');
  await page.getByTestId('layers').getByText('Launch plan').waitFor();
  await clean();
});

await check('the tool bar places cards, an arrow is dragged out of a card, undo and redo', async () => {
  const { page, clean } = await open();
  await fresh(page);
  await place(page, 'tool-text', 200, 200, 'First');
  await place(page, 'tool-note', 600, 200, 'Second');
  await page.getByTestId('tool-shape').click();
  await page.getByTestId('shape-diamond').click();
  const d = await at(page, 400, 450);
  await page.mouse.click(d.x, d.y);
  await page.keyboard.press('Escape');
  assert.strictEqual(await nodes(page).count(), 3);

  // Select First, drag from its right dot onto Second.
  const first = await middle(page, 'First');
  await page.mouse.click(first.x, first.y);
  const dot = page.locator('[data-handle=right]');
  // The bar over the selection slides from the diamond to First: wait until
  // nothing covers the dot.
  await dot.hover();
  const from = (await dot.boundingBox())!;
  const to = await middle(page, 'Second');
  await drag(page, { x: from.x + from.width / 2, y: from.y + from.height / 2 }, to);
  await edges(page).first().waitFor();
  assert.strictEqual(await edges(page).count(), 1);

  await page.getByTestId('undo').click();
  assert.strictEqual(await edges(page).count(), 0, 'undo takes the arrow back');
  await page.getByTestId('redo').click();
  assert.strictEqual(await edges(page).count(), 1, 'redo puts it back');
  await clean();
});

await check('a dot dragged to empty canvas makes a new card there, already being written', async () => {
  const { page, clean } = await open();
  await fresh(page);
  await place(page, 'tool-text', 200, 200, 'Start');
  const s = await middle(page, 'Start');
  await page.mouse.click(s.x, s.y);
  const dot = (await page.locator('[data-handle=bottom]').boundingBox())!;
  const to = await at(page, 200, 420);
  await drag(page, { x: dot.x + dot.width / 2, y: dot.y + dot.height / 2 }, to);
  await page.getByRole('textbox', { name: 'Card text, in Markdown' }).fill('Next');
  await page.keyboard.press('Escape');
  await card(page, 'Next').waitFor();
  assert.strictEqual(await edges(page).count(), 1);
  await clean();
});

await check('moving a card shows guides where it lines up, and resizing shows its size', async () => {
  const { page, clean } = await open();
  await fresh(page);
  await place(page, 'tool-text', 200, 200, 'Left');
  await place(page, 'tool-text', 600, 380, 'Right');
  const r = await middle(page, 'Right');
  const l = await middle(page, 'Left');
  // Drag Right up to Left's row, a few pixels off: it snaps and a guide shows.
  await drag(page, r, { x: r.x, y: l.y + 3 }, async () => {
    assert.ok((await page.locator('.dg-guide').count()) > 0, 'a guide while lined up');
  });
  const after = await middle(page, 'Right');
  assert.ok(Math.abs(after.y - l.y) < 1, `snapped to the row (${after.y} vs ${l.y})`);

  const grip = (await page.locator('[data-resize].se').boundingBox())!;
  await drag(page, { x: grip.x + 4, y: grip.y + 4 }, { x: grip.x + 64, y: grip.y + 44 }, async () => {
    await page.getByTestId('size-tag').waitFor();
  });
  assert.match(await page.getByTestId('size-tag').textContent() ?? '', /^\d+ × \d+$/);
  await clean();
});

await check('the properties panel recolours a card and the layers select it', async () => {
  const { page, clean } = await open();
  await fresh(page);
  await place(page, 'tool-text', 300, 300, 'Paint me');
  await page.getByTestId('layers').getByText('Paint me').click();
  await page.getByTestId('props-fill').getByRole('radio').nth(1).click();
  assert.match((await card(page, 'Paint me').getAttribute('class')) ?? '', /colored/);
  await clean();
});

await check('a template lands where the click is', async () => {
  const { page, clean } = await open();
  await fresh(page);
  await page.getByTestId('tool-template').click();
  await page.getByTestId('template-flowchart').click();
  const p = await at(page, 400, 300);
  await page.mouse.click(p.x, p.y);
  assert.ok((await nodes(page).count()) >= 5);
  assert.ok((await edges(page).count()) >= 4);
  await clean();
});

await check('the chrome speaks Slovak and German', async () => {
  for (const [locale, words] of [['sk-SK', 'Nástroje'], ['de-DE', 'Werkzeuge']] as const) {
    const { page, clean } = await open({ locale });
    assert.strictEqual(await page.getByTestId('tool-bar').getAttribute('aria-label'), words);
    await clean();
  }
});

await check('phone width: no sideways scroll, the canvas still takes a card', async () => {
  const { page, clean } = await open({ viewport: { width: 390, height: 844 } });
  await fresh(page);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1), 'no sideways scroll');
  await place(page, 'tool-text', 120, 160, 'On a phone');
  await card(page, 'On a phone').waitFor();
  await clean();
});

await check('dark theme: the canvas follows the house tokens', async () => {
  const { page, clean } = await open({ scheme: 'dark' });
  const ground = await page.getByTestId('diagram-wrap').evaluate((e) => getComputedStyle(e).backgroundColor);
  assert.notStrictEqual(ground, 'rgb(255, 255, 255)');
  await clean();
});

await browser.close();
closeServer();
finish();
