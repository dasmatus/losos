/* What the LosOS app takes out of the page on macOS and puts in the menu
 * bar, and how the page follows the system's scale and Liquid Glass slider.
 *
 * LOSOS_SHOTS=<dir> also writes a screenshot of each there. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { acts, type AppPage, open, shot, stop, synced, syncRows } from './app-frame.ts';
import { runner } from './harness.ts';

const { check, finish } = runner();
const choose = (page: Page, id: string) => page.evaluate((to) => (window as unknown as AppPage).__LOSOS_APP__?.chosen(to), id);

await check("the menu bar gets the sidebar's places, and a choice goes there", async () => {
  const { page, close } = await open({ controls: 'system' });
  await page.waitForFunction(() => ((window as unknown as AppPage).__given?.pages.length ?? 0) > 3);
  const pages = await page.evaluate(() => (window as unknown as AppPage).__given?.pages ?? []);
  assert.deepEqual(pages[0], { label: 'Overview', to: '/', children: [] });
  const settings = pages.find((at) => at.label === 'Settings');
  assert.ok((settings?.children.length ?? 0) > 3);
  await choose(page, 'go:/storage');
  await page.waitForURL('**/storage');
  await choose(page, 'back');
  await page.waitForURL((url) => url.pathname === '/');
  await close();
});

await check('search and the sidebar answer the menu bar', async () => {
  const { page, close } = await open({ controls: 'system' });
  const nav = page.locator('nav[data-slot=sidebar]');
  await choose(page, 'sidebar');
  await page.locator('nav[data-slot=sidebar][data-state=collapsed]').waitFor();
  await choose(page, 'sidebar');
  await page.locator('nav[data-slot=sidebar][data-state=expanded]').waitFor();
  assert.equal(await nav.count(), 1);
  await choose(page, 'search');
  await page.getByRole('combobox').first().waitFor();
  await close();
});

await check('what the menu bar has is not in the page as well', async () => {
  const { page, close } = await open({ controls: 'system', path: '/settings/account' });
  await page.getByTestId('folds-toggle-all').waitFor();
  await synced(page, false);
  assert.equal(await page.locator('[data-losos-app-slot] button').count(), 0);
  assert.equal(await page.getByText('Files on this device').isVisible(), false);
  await synced(page, true);
  await syncRows(page);
  assert.equal(await page.locator('[data-losos-app-slot] button').count(), 1);
  await shot(page, 'app-menus');
  await close();
});

await check('the keys of a browser zoom the window where there is no menu bar', async () => {
  const { page, close } = await open({ controls: 'page' });
  for (const key of ['Control+Equal', 'Control+Minus', 'Control+0']) await page.keyboard.press(key);
  const due = ['zoom-in', 'zoom-out', 'zoom-reset'];
  const done = await acts(page);
  assert.deepEqual(due.filter((name) => !done.includes(name)), []);
  await close();
});

await check("the space for macOS's own buttons keeps its size as the page grows", async () => {
  const { page, close } = await open({ controls: 'system' });
  const space = page.locator('nav [data-losos-app-space]');
  assert.equal((await space.boundingBox())?.height, 32);
  await page.evaluate(() => (window as unknown as AppPage).__LOSOS_APP__?.zoomed(2));
  assert.equal((await space.boundingBox())?.height, 16);
  await close();
});

await check('the Liquid Glass slider moves the glass of the page', async () => {
  const mac = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) LosOSApp/0.1.0 (system)';
  const { page, close } = await open({ controls: 'system', agent: mac });
  const tint = page.locator('nav[data-slot=sidebar] [data-slot=liquid-glass-tint]').first();
  const at = async (amount: number | null, behind = false) => {
    await page.evaluate((next) => (window as unknown as AppPage).__LOSOS_APP__?.glass(next), { behind, amount });
    return tint.evaluate((own) => getComputedStyle(own).backgroundColor);
  };
  const usual = await at(null);
  assert.equal(await at(0), 'rgba(255, 255, 255, 0.35)');
  assert.equal(await at(1), 'rgba(255, 255, 255, 0.95)');
  assert.equal(await at(null), usual);
  // Over the system's own glass the page has no ground of its own there.
  await at(0.5, true);
  await page.waitForFunction(() => getComputedStyle(document.body).backgroundColor === 'rgba(0, 0, 0, 0)');
  assert.notEqual(await page.locator('[data-shell-body] > main').evaluate((own) => getComputedStyle(own).backgroundColor), 'rgba(0, 0, 0, 0)');
  await shot(page, 'app-glass');
  await close();
});

await stop();
finish();
