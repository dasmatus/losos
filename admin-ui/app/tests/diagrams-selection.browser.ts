/* Text selection in LosOS Diagrams: no drag on the canvas selects the words
 * on it, and a drag inside the card being typed into selects its text and
 * leaves the editor open. WebKit's side is diagrams-selection.unit.ts. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { at, card, drag, fresh, middle, openDiagrams, place } from './diagrams-page.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

async function nothingSelected(page: Page, what: string) {
  assert.strictEqual(await page.evaluate(() => String(getSelection())), '', `${what} selects no text`);
}

await check('drawing an arrow, moving, resizing and the selection rectangle select no text', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-text', 340, 200, 'Desk');
  await place(page, 'tool-text', 340, 500, 'Shelf');
  const empty = await at(page, 60, 640);
  await page.mouse.click(empty.x, empty.y);
  const desk = await middle(page, 'Desk');
  await page.mouse.move(desk.x, desk.y);
  const dot = (await page.locator('[data-handle=bottom]').boundingBox())!;
  await drag(page, { x: dot.x + dot.width / 2, y: dot.y + dot.height / 2 }, await middle(page, 'Shelf'), () => nothingSelected(page, 'an arrow'));
  await page.mouse.click(empty.x, empty.y);
  await drag(page, await at(page, 80, 60), await at(page, 600, 620), () => nothingSelected(page, 'the selection rectangle'));
  await page.mouse.click(empty.x, empty.y);
  await drag(page, desk, await at(page, 300, 330), () => nothingSelected(page, 'moving a card'));
  const grip = (await page.locator('[data-resize=se]').boundingBox())!;
  await drag(page, { x: grip.x + grip.width / 2, y: grip.y + grip.height / 2 }, await at(page, 560, 560), () => nothingSelected(page, 'resizing a card'));
  assert.notStrictEqual(await page.getByTestId('size-tag').textContent(), '250 × 60', 'the corner resized the card');
  await clean();
});

await check('a drag inside the card being typed into selects its text', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-text', 340, 300, 'Pick these words');
  const m = await middle(page, 'Pick these words');
  await page.mouse.dblclick(m.x, m.y);
  const words = page.getByRole('textbox', { name: 'Card text, in Markdown' });
  const b = (await words.boundingBox())!;
  await drag(page, { x: b.x + 1, y: b.y + 10 }, { x: b.x + b.width - 4, y: b.y + 10 });
  assert.strictEqual(await words.evaluate((el: HTMLTextAreaElement) => el.value.slice(el.selectionStart, el.selectionEnd)), 'Pick these words');
  await page.keyboard.type('Typed over');
  await page.keyboard.press('Escape');
  await card(page, 'Typed over').waitFor();
  await clean();
});

await browser.close();
closeServer();
finish();
