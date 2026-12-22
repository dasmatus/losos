/* The compact rail: every section with pages of its own opens them in a
 * flyout beside its icon, and the icons stand in one column. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { openStore, owner } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

const everywhere = { ...owner(), shared: ['cloud'] };

await check('the Store\'s pages open in a flyout beside the icon', async () => {
  const { page, clean } = await openStore(ground, { rail: true });
  const trigger = page.getByTestId('sidebar-flyout-apps');
  await trigger.waitFor();
  assert.equal(await trigger.getAttribute('aria-label'), 'Store', 'icon is named');
  await trigger.hover();
  const menu = page.getByTestId('sidebar-flyout-apps-menu');
  await menu.waitFor();
  await menu.locator('[data-view="templates"]').click();
  await page.locator('[data-store-view="templates"]').waitFor();
  await clean();
});

await check('compact rail: Mesh, Settings and Cloud each open a flyout of their own', async () => {
  const { page, clean } = await openStore(ground, { me: everywhere, rail: true });
  const mesh = page.getByTestId('sidebar-flyout-mesh');
  await mesh.waitFor();
  assert.equal(await mesh.getAttribute('aria-label'), 'Mesh', 'Mesh icon is named');
  await mesh.hover();
  const meshMenu = page.getByTestId('sidebar-flyout-mesh-menu');
  await meshMenu.waitFor();
  assert.ok((await meshMenu.innerText()).includes('Market'), 'Market in Mesh flyout');
  assert.equal(await meshMenu.locator('[data-href="/machines"]').count(), 1, 'Machines in Mesh flyout');
  assert.equal(await meshMenu.locator('[data-href="/settings/market"]').count(), 1, 'Market destination');

  const settings = page.getByTestId('sidebar-flyout-settings');
  await settings.hover();
  const settingsMenu = page.getByTestId('sidebar-flyout-settings-menu');
  await settingsMenu.waitFor();
  assert.equal(await meshMenu.count(), 0, 'Mesh flyout closed when Settings opened');
  assert.ok((await settingsMenu.innerText()).includes('Network'), 'Network in Settings flyout');
  assert.equal(await settingsMenu.locator('[data-href="/settings/network"]').count(), 1, 'Network destination');

  const cloud = page.getByTestId('sidebar-flyout-cloud');
  await cloud.waitFor();
  assert.equal(await cloud.getAttribute('aria-label'), 'Cloud', 'Cloud icon is named');
  await cloud.hover();
  const cloudMenu = page.getByTestId('sidebar-flyout-cloud-menu');
  await cloudMenu.waitFor();
  assert.ok((await cloudMenu.innerText()).includes('Photos'), 'Photos in Cloud flyout');
  assert.equal(await cloudMenu.locator('[data-href="/cloud/photos"]').count(), 1, 'Photos is a Cloud destination');
  await clean();
});

await check('compact rail: the notification bell sits directly above the account button', async () => {
  const { page, clean } = await openStore(ground, { rail: true });
  const bell = page.getByTestId('notification-bell');
  const person = page.getByTestId('signed-in-as');
  await bell.waitFor();
  await person.waitFor();
  const bellBox = await bell.boundingBox();
  const personBox = await person.boundingBox();
  assert.ok(bellBox !== null && personBox !== null, 'footer controls missing');
  assert.ok(bellBox.y + bellBox.height <= personBox.y + 2, 'bell is not above the account button');
  assert.ok(Math.abs(bellBox.x - personBox.x) <= 8, 'bell is not stacked on the account button');
  await clean();
});

await check('compact rail: section icons share one vertical column', async () => {
  const { page, clean } = await openStore(ground, { me: everywhere, rail: true });
  const buttons = page.locator('[data-slot="sidebar-content"] [data-slot="sidebar-menu-button"]');
  const n = await buttons.count();
  assert.ok(n >= 4, `too few rail buttons: ${n}`);
  const xs: number[] = [];
  for (let i = 0; i < n; i++) {
    const box = await buttons.nth(i).boundingBox();
    if (box !== null) xs.push(Math.round(box.x));
  }
  const spread = Math.max(...xs) - Math.min(...xs);
  assert.ok(spread <= 2, `rail icons zigzag by ${spread}px: ${xs.join(',')}`);
  await clean();
});

await browser.close();
await close();
finish();
