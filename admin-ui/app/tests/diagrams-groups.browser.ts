/* LosOS Diagrams: what a press on the drawing reaches. A group is renamed
 * from its name on the canvas, the bar over it and the properties panel; a
 * double click on a card types into that card; and the bar over a
 * selection leaves all four of a card's arrow dots free to drag from. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { at, card, drag, edges, fresh, middle, nodes, openDiagrams, place } from './diagrams-page.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function nameField(page: Page) {
  return page.getByTestId('diagram').getByRole('textbox', { name: 'Group name' });
}

/** The bar has stopped moving once two looks in a row find it in one place. */
async function barStill(page: Page) {
  const bar = page.locator('[data-slot=quick-actions]');
  await bar.waitFor();
  let last = '';
  for (;;) {
    const now = JSON.stringify(await bar.boundingBox());
    if (now === last) return;
    last = now;
    await page.waitForTimeout(100);
  }
}

async function doubleClickName(page: Page) {
  const b = (await page.locator('[data-group-label]').boundingBox())!;
  await page.mouse.dblclick(b.x + b.width / 2, b.y + b.height / 2);
}

await check('a double click on a group\'s name renames it, picked or not, zoomed or not', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-group', 400, 350);
  await barStill(page);
  await doubleClickName(page);
  await nameField(page).fill('Kitchen');
  await page.keyboard.press('Enter');
  await card(page, 'Kitchen').waitFor();

  const empty = await at(page, 60, 600);
  await page.mouse.click(empty.x, empty.y);
  await doubleClickName(page);
  await nameField(page).fill('Garage');
  await page.keyboard.press('Enter');
  await card(page, 'Garage').waitFor();

  await page.getByRole('button', { name: 'Zoom in' }).click();
  await barStill(page);
  await doubleClickName(page);
  await nameField(page).fill('Garden');
  await page.keyboard.press('Enter');
  await card(page, 'Garden').waitFor();
  assert.strictEqual(await nodes(page).count(), 1, 'no card was added by the double clicks');
  await clean();
});

await check('the bar and the properties panel rename a group, and one undo takes it back', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-group', 400, 350);
  await page.locator('[data-slot=quick-actions]').getByRole('button', { name: 'Rename' }).click();
  await nameField(page).fill('Servers');
  await page.keyboard.press('Enter');
  await card(page, 'Servers').waitFor();

  await page.getByTestId('group-name').fill('Mail servers');
  await page.keyboard.press('Enter');
  await card(page, 'Mail servers').waitFor();
  await page.getByTestId('layers').getByText('Mail servers').waitFor();
  await page.getByTestId('undo').click();
  await card(page, 'Servers').waitFor();
  assert.strictEqual(await page.getByTestId('group-name').inputValue(), 'Servers');
  await clean();
});

await check('a double click on a card types into that card', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-text', 400, 350, 'Draft');
  const m = await middle(page, 'Draft');
  await page.mouse.dblclick(m.x, m.y);
  const words = page.getByRole('textbox', { name: 'Card text, in Markdown' });
  assert.strictEqual(await words.inputValue(), 'Draft');
  await words.fill('Final');
  await page.keyboard.press('Escape');
  await card(page, 'Final').waitFor();
  assert.strictEqual(await nodes(page).count(), 1);
  await clean();
});

await check('an arrow is dragged from every side of a picked card, the top one too', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-text', 340, 300, 'Hub');
  const ends = { top: [340, 90], right: [620, 300], bottom: [340, 500], left: [80, 300] } as const;
  let drawn = 0;
  for (const [side, [x, y]] of Object.entries(ends)) {
    const hub = await middle(page, 'Hub');
    await page.mouse.click(hub.x, hub.y);
    await barStill(page);
    const dot = (await page.locator(`[data-handle=${side}]`).boundingBox())!;
    await drag(page, { x: dot.x + dot.width / 2, y: dot.y + dot.height / 2 }, await at(page, x, y));
    await page.getByRole('textbox', { name: 'Card text, in Markdown' }).fill(side);
    await page.keyboard.press('Escape');
    await card(page, side).waitFor();
    drawn += 1;
    assert.strictEqual(await edges(page).count(), drawn, `an arrow from the ${side}`);
  }
  await clean();
});

await check('an arrow is dragged from a hovered card that is not picked, inside a group', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-group', 340, 330);
  await place(page, 'tool-text', 340, 330, 'Inside');
  const empty = await at(page, 60, 600);
  await page.mouse.click(empty.x, empty.y);
  let drawn = 0;
  for (const side of ['top', 'right', 'bottom', 'left'] as const) {
    // Slowly, as a hand does: every step is one the page sees.
    const from = await middle(page, 'Inside');
    await page.mouse.move(from.x, from.y);
    const dot = page.locator(`[data-handle=${side}]`);
    const b = (await dot.boundingBox())!;
    const to = { x: b.x + b.width / 2, y: b.y + b.height / 2 };
    for (let i = 1; i <= 40; i++) {
      await page.mouse.move(from.x + ((to.x - from.x) * i) / 40, from.y + ((to.y - from.y) * i) / 40);
      await page.evaluate(() => new Promise(requestAnimationFrame));
      assert.strictEqual(await dot.count(), 1, `the ${side} dot stays up on the way to it`);
    }
    const end = await at(page, 60, 100 + drawn * 120);
    await drag(page, to, end);
    await page.getByRole('textbox', { name: 'Card text, in Markdown' }).fill(side);
    await page.keyboard.press('Escape');
    drawn += 1;
    assert.strictEqual(await edges(page).count(), drawn, `an arrow from the ${side}`);
    await page.mouse.click(empty.x, empty.y);
    await page.waitForFunction(() => document.querySelectorAll('[data-handle]').length === 0);
  }
  await clean();
});

await check('with no room above, the bar goes under the card and its size, clear of the dots', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-text', 340, 60, 'High');
  await barStill(page);
  const bar = (await page.locator('[data-slot=quick-actions]').boundingBox())!;
  const size = (await page.getByTestId('size-tag').boundingBox())!;
  assert.ok(bar.y >= size.y + size.height, `the bar (${bar.y}) is under the size (${size.y + size.height})`);
  await clean();
});

await browser.close();
closeServer();
finish();
