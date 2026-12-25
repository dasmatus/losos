/* The offline banner follows the network, whichever comes first: the box's
 * answer or the browser's own word (src/offline/reachability.ts). The
 * browser's word is a flag the check sets, so neither has to race. */

import assert from './assert.ts';
import type { Page } from 'playwright';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

/** A page that believes it is online or not, as `plugged` last said. */
async function open(plugged: boolean): Promise<Page> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
  await page.addInitScript((on) => {
    Object.assign(window, { plugged: on });
    Object.defineProperty(navigator, 'onLine', { get: () => (window as unknown as { plugged: boolean }).plugged });
  }, plugged);
  await shellRoutes(page);
  await page.goto(`${origin}/`);
  return page;
}

const plug = (page: Page, on: boolean) =>
  page.evaluate((value) => {
    Object.assign(window, { plugged: value });
    window.dispatchEvent(new Event(value ? 'online' : 'offline'));
  }, on);
const banner = (page: Page) => page.getByTestId('offline-banner');

console.log('admin-ui reachability checks');

await check('a page loaded without a network drops the banner once there is one', async () => {
  const page = await open(false);
  await banner(page).waitFor();
  await plug(page, true);
  await banner(page).waitFor({ state: 'detached', timeout: 10_000 });
  await page.close();
});

await check('an answer that lands after the network went leaves the banner up', async () => {
  const page = await open(true);
  await page.getByTestId('desktop').waitFor();
  await page.waitForLoadState('networkidle');
  // The network comes back, which asks the box, and goes before it answers.
  const late = Promise.withResolvers<void>();
  await page.route('**/api/health', async (route) => {
    await late.promise;
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ ok: true }) });
  });
  const asked = page.waitForRequest('**/api/health');
  await plug(page, true);
  await asked;
  await plug(page, false);
  await banner(page).waitFor();
  const answered = page.waitForResponse('**/api/health');
  late.resolve();
  await answered;
  await page.waitForTimeout(300);
  assert.equal(await banner(page).count(), 1, 'the late answer took the banner away');
  await page.close();
});

await browser.close();
await closeServer();
finish();
