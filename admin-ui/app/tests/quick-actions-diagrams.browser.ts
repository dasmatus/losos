/* The bar over a selection in LosOS Diagrams (components/quick-actions.tsx):
 * two cards picked together get a colour, an arrow between them and Delete
 * from the bar, and the arrow keys walk the bar without moving the cards.
 * The Office and Notes half is quick-actions.browser.ts. */

import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import type { Page, Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
const quick = (page: Page) => page.locator('[data-slot=quick-actions]');
const action = (page: Page, id: string) => quick(page).locator(`[data-action="${id}"]`);

const TOKEN = 'c'.repeat(64);

async function openDiagrams() {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), TOKEN);
  await shellRoutes(page);
  await page.route('**/api/settings', (route) => json(route, 200, { hostName: 'mattbox', sharingMyStorage: false, cluster: { enable: false } }));
  await page.route('**/api/edge', (route) => json(route, 200, { path: 'none', edges: [] }));
  await page.route('**/api/vms', (route) => json(route, 200, { available: false, reason: 'notSharing' }));
  await page.route('**/api/assistant', (route) => json(route, 200, { available: false }));
  await page.route('**/cloud/api/**', (route) => json(route, 401, { error: 'signIn', code: 'signIn' }));
  await page.goto(origin + '/diagrams/?canvas=svg');
  await page.getByTestId('lab').waitFor({ timeout: 15000 });
  await page.getByTestId('lab-splash').waitFor({ state: 'detached', timeout: 15000 });
  await page.getByTestId('file-menu').click();
  await page.getByTestId('file-new').click();
  await page.getByTestId('diagram-empty').waitFor();
  return { page, errors };
}

async function addCard(page: Page, x: number, y: number, words: string): Promise<void> {
  const box = (await page.getByTestId('diagram-wrap').boundingBox())!;
  await page.mouse.dblclick(box.x + x, box.y + y);
  const editor = page.getByRole('textbox', { name: 'Card text' });
  await editor.waitFor();
  await editor.fill(words);
  await page.keyboard.press('Escape');
  await editor.waitFor({ state: 'detached' });
}

await check('two cards picked in Diagrams get a colour, an arrow and Delete from the bar', async () => {
  const { page, errors } = await openDiagrams();
  await addCard(page, 300, 300, 'Seeds');
  await addCard(page, 700, 300, 'Seedlings');
  const card = (label: string) => page.locator(`[data-testid=diagram] [data-node][aria-label="${label}"]`);
  await card('Seeds').click();
  await card('Seedlings').click({ modifiers: ['Shift'] });
  await quick(page).waitFor();
  const bar = (await quick(page).boundingBox())!;
  const a = (await card('Seeds').boundingBox())!;
  assert.ok(bar.y + bar.height <= a.y, 'the bar sits above the cards');

  await action(page, 'color').click();
  await page.locator('[data-quick-popup] [data-option="4"]').click();
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=diagram] .dg-node.colored').length === 2);

  // The arrows walk the bar and leave the cards where they are.
  const before = (await card('Seeds').boundingBox())!;
  await page.keyboard.press('Alt+F10');
  await page.keyboard.press('ArrowRight');
  const after = (await card('Seeds').boundingBox())!;
  assert.equal(after.x, before.x, 'the arrow key moved the focus, not the cards');
  await page.keyboard.press('Escape');
  await quick(page).waitFor({ state: 'detached' });
  assert.equal(await page.evaluate(() => document.activeElement?.getAttribute('data-testid')), 'diagram', 'the canvas has the keys again');

  await card('Seeds').click();
  await card('Seedlings').click({ modifiers: ['Shift'] });
  await action(page, 'connect').click();
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=diagram] [data-edge]').length === 1);

  await card('Seeds').click();
  await card('Seedlings').click({ modifiers: ['Shift'] });
  await action(page, 'delete').click();
  await page.getByTestId('diagram-empty').waitFor();
  await quick(page).waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await closeServer();
finish();
