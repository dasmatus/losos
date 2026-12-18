/* The settings pages as accordions (src/screens/settings/folds.tsx): the
 * first section of a page open, the rest folded until opened, a folded
 * panel still reached by find in page, and "Open all" kept for the next
 * page. Against dist/, the API stubbed, like the other browser checks.
 *
 *   bun run build && bun tests/settings-folds.browser.ts */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve();
const browser = await launch();
const { check, finish } = runner();

const boxSettings = { hostName: 'mattbox', sharingMyStorage: false, proxyEnable: false, clusterEnable: false };

/** A signed-in page with the folds as shipped, not the checks' "Open all". */
async function open(path: string): Promise<Page> {
  const page = await browser.newPage();
  await page.addInitScript(() => {
    // Once per page: the harness's "Open all" seed, which ran first, is undone.
    if (localStorage.getItem('losos-check-folds-shipped') !== null) return;
    localStorage.setItem('losos-check-folds-shipped', '1');
    localStorage.removeItem('losos-settings-folds');
  });
  await shellRoutes(page);
  const json = (route: Route, body: unknown) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
  await page.route('**/api/settings', (route) => json(route, boxSettings));
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return page;
}

const folds = (page: Page) => page.locator('section[data-fold]');
const trigger = (page: Page, n: number) => folds(page).nth(n).locator('[data-slot=accordion-trigger]');
const panel = (page: Page, n: number) => folds(page).nth(n).locator('[data-slot=accordion-content]');

await check('a settings page opens its first section and folds the rest until found', async () => {
  const page = await open('/settings/network');
  await folds(page).first().waitFor();
  assert.ok((await folds(page).count()) >= 2, 'the network page draws at least two folds');
  assert.equal(await trigger(page, 0).getAttribute('aria-expanded'), 'true', 'the first section starts folded');
  assert.equal(await panel(page, 0).isVisible(), true);
  assert.equal(await trigger(page, 1).getAttribute('aria-expanded'), 'false', 'a later section starts open');
  assert.equal(await panel(page, 1).getAttribute('hidden'), 'until-found', 'a folded panel is not hidden until found');
  // The keyboard opens a fold.
  await trigger(page, 1).focus();
  await page.keyboard.press('Enter');
  assert.equal(await trigger(page, 1).getAttribute('aria-expanded'), 'true');
  await panel(page, 1).waitFor({ state: 'visible' });
  await page.close();
});

await check('"Open all" opens every fold and is kept for the next page', async () => {
  const page = await open('/settings/network');
  await folds(page).first().waitFor();
  await page.getByTestId('folds-toggle-all').click();
  const count = await folds(page).count();
  for (let n = 0; n < count; n++) assert.equal(await trigger(page, n).getAttribute('aria-expanded'), 'true');
  assert.equal(await page.evaluate(() => localStorage.getItem('losos-settings-folds')), 'open');
  await page.goto(origin + '/settings/security', { waitUntil: 'networkidle' });
  await folds(page).first().waitFor();
  const later = await folds(page).count();
  for (let n = 0; n < later; n++) assert.equal(await trigger(page, n).getAttribute('aria-expanded'), 'true');
  await page.close();
});

await browser.close();
closeServer();
finish();
