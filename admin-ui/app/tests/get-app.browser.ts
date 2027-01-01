/* The buttons for the LosOS app's stores: a phone is offered its own in the
 * install banner, and LosOS Cloud's Devices page has them all. */

import assert from './assert.ts';
import type { Page } from 'playwright';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

enum Phone {
  Apple = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1',
  Android = 'Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36',
}

async function open(userAgent: Phone, path: string): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, userAgent });
  const page = await context.newPage();
  await shellRoutes(page);
  await page.goto(`${origin}${path}`);
  return page;
}

const addresses = (page: Page, scope: string): Promise<(string | null)[]> =>
  page.locator(`${scope} a`).evaluateAll((links) => links.map((link) => link.getAttribute('href')));

await check('an iPhone is offered AltStore, SideStore and GitHub, and only their badges', async () => {
  const page = await open(Phone.Apple, '/');
  const offer = page.locator('[data-testid="install-offer"]');
  await offer.waitFor();
  assert.equal(await offer.locator('[data-app-stores]').getAttribute('data-app-stores'), 'apple');
  const links = await addresses(page, '[data-testid="install-offer"]');
  assert.ok(links.includes('altstore-classic://source?url=https%3A%2F%2Flosos.dasmat.us%2Faltstore.json'), links.join(' '));
  assert.ok(links.includes('sidestore://source?url=https%3A%2F%2Flosos.dasmat.us%2Faltstore.json'), links.join(' '));
  assert.ok(links.includes('https://losos.dasmat.us/get/apple/'), links.join(' '));
  assert.equal(await offer.locator('[data-app-stores] > :not([data-store-badge])').count(), 0);
  await page.context().close();
});

await check('an Android phone is offered F-Droid and GitHub, and no AltStore', async () => {
  const page = await open(Phone.Android, '/');
  await page.locator('[data-testid="desktop"]').waitFor();
  await page.evaluate(() => window.dispatchEvent(new Event('beforeinstallprompt')));
  await page.locator('[data-testid="install-offer"]').waitFor();
  const links = await addresses(page, '[data-testid="install-offer"]');
  assert.equal(links.length, 2);
  assert.equal(links[1], 'https://losos.dasmat.us/get/android/');
  assert.match(links[0] ?? '', /^https:\/\/fdroid\.link\/#https:\/\/losos\.dasmat\.us\/fdroid\/repo\?fingerprint=[0-9A-F]{64}$/);
  await page.context().close();
});

await check('the Devices page of LosOS Cloud has every store and fits a phone', async () => {
  const page = await open(Phone.Android, '/cloud/devices');
  await page.locator('[data-testid="get-app"]').waitFor();
  const devices = await page.locator('[data-app-stores]').evaluateAll((all) => all.map((one) => one.getAttribute('data-app-stores')));
  assert.deepEqual([...new Set(devices)].sort(), ['android', 'apple', 'linux', 'mac', 'windows']);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), 'no sideways scrolling');
  await page.context().close();
});

await browser.close();
await closeServer();
finish();
