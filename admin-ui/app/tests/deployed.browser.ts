/* The Store's services once they are on the box: how each is doing, why one
 * does not work, its page, its pin on the sidebar and taking it off. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { deployedApp, deployedService } from './deployed-fixtures.ts';
import { launch, runner, serve } from './harness.ts';
import { member, openStore } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

/** The box of store-fixtures.ts has Jellyfin installed as `installed-2`. */
const jellyfin = deployedService('installed-2', 'Jellyfin');
const row = (page: Page, key: string) => page.locator(`[data-testid=box-app][data-key="${key}"]`);
const pinned = (page: Page) => page.getByRole('group', { name: 'Pinned' });

await check('a running service opens on its own port, beside the apps', async () => {
  const { page, clean } = await openStore(ground, { deployed: [deployedApp('notes', { name: 'Notes' }), jellyfin] });
  await page.getByRole('heading', { name: 'Apps and services' }).waitFor();
  assert.match(await row(page, jellyfin.key).innerText(), /Jellyfin\s+Running\s+notshared/);
  const link = page.getByRole('link', { name: 'Open Jellyfin' });
  assert.equal(await link.getAttribute('href'), 'http://127.0.0.1:30002/');
  assert.equal(await link.getAttribute('target'), '_blank');
  assert.equal(await page.getByTestId('box-app').count(), 2);
  await clean();
});

await check('a service that does not work says why, and has nothing to open', async () => {
  const message = 'The image could not be downloaded.';
  const { page, clean } = await openStore(ground, { deployed: [{ ...jellyfin, state: 'failed', message }] });
  const state = row(page, jellyfin.key).getByTestId('deployed-state').filter({ visible: true });
  await state.waitFor();
  assert.equal(await state.innerText(), 'Not working');
  assert.equal(await page.getByRole('link', { name: 'Open Jellyfin' }).count(), 0);
  await state.hover();
  await page.getByText(message).filter({ visible: true }).first().waitFor();
  await clean();
});

await check('the state follows the box without a reload', async () => {
  const { page, deployed, clean } = await openStore(ground, { deployed: [{ ...jellyfin, state: 'preparing' }] });
  await row(page, jellyfin.key).getByText('Installing').filter({ visible: true }).waitFor();
  deployed.splice(0, 1, jellyfin);
  await page.getByRole('link', { name: 'Open Jellyfin' }).waitFor();
  await clean();
});

await check('a service is pinned from its row, and the pin opens it', async () => {
  const { page, deployed, pins, clean } = await openStore(ground, { deployed: [jellyfin] });
  await page.getByRole('button', { name: 'Pin Jellyfin' }).click();
  const pin = pinned(page).getByRole('link', { name: 'Jellyfin' });
  await pin.waitFor();
  assert.deepEqual(pins, [{ kind: 'service', install: 'installed-2' }]);
  assert.equal(await pin.getAttribute('href'), 'http://127.0.0.1:30002/');
  assert.equal(await pin.locator('[data-pin-state]').count(), 0, 'a running one needs no mark');

  // It stops working: the pin says so and leads to the Store.
  deployed.splice(0, 1, { ...jellyfin, state: 'failed', message: 'It ended by itself.' });
  await pinned(page).locator('[data-pin-state=failed]').waitFor();
  const broken = pinned(page).getByRole('link', { name: /Jellyfin/ });
  assert.equal(await broken.getAttribute('href'), '/apps');
  assert.equal(await broken.getAttribute('title'), 'Jellyfin · Not working');
  await clean();
});

await check('the pins dialog lists services, and the search opens one', async () => {
  const { page, pins, clean } = await openStore(ground, { deployed: [jellyfin] });
  await page.keyboard.press('Control+Shift+P');
  await page.getByRole('combobox').fill('jellyfin');
  await page.getByRole('option').filter({ hasText: 'Running' }).waitFor();
  await page.keyboard.press('Escape');
  await pinned(page).getByRole('button', { name: 'Edit pins' }).click();
  const dialog = page.getByRole('dialog', { name: 'Pins' });
  await dialog.getByRole('button', { name: 'Pin Jellyfin' }).click();
  await dialog.getByRole('button', { name: 'Unpin Jellyfin' }).first().waitFor();
  assert.deepEqual(pins, [{ kind: 'service', install: 'installed-2' }]);
  await clean();
});

await check('Installed shows the same state, page and pin', async () => {
  const { page, clean } = await openStore(ground, { view: 'installed', deployed: [jellyfin] });
  const item = page.getByTestId('store-installed-item').filter({ hasText: 'Jellyfin' });
  await item.getByText('Running').filter({ visible: true }).waitFor();
  assert.equal(await item.getByRole('link', { name: 'Open Jellyfin' }).count(), 1);
  assert.equal(await item.getByRole('button', { name: 'Pin Jellyfin' }).count(), 1);
  await clean();
});

await check('an administrator takes a service off; anyone else only opens it', async () => {
  const { page, hits, clean } = await openStore(ground, { deployed: [jellyfin] });
  await row(page, jellyfin.key).getByRole('button', { name: 'Remove Jellyfin' }).click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  assert.ok(hits.includes('DELETE /api/store/installed/installed-2'));
  await clean();
  const theirs = await openStore(ground, { me: member(), deployed: [jellyfin] });
  await theirs.page.getByRole('link', { name: 'Open Jellyfin' }).waitFor();
  assert.equal(await theirs.page.getByRole('button', { name: 'Remove Jellyfin' }).count(), 0);
  await theirs.clean();
});

await check('a phone fits the list', async () => {
  const long = deployedService('installed-9', 'A service with quite a long name', { frontPort: 30009 });
  const { page, clean } = await openStore(ground, { width: 390, deployed: [jellyfin, long] });
  await row(page, long.key).waitFor();
  if (Bun.env.SCREENSHOTS !== undefined) await page.screenshot({ path: `${Bun.env.SCREENSHOTS}/deployed-phone.png` });
  for (const button of await page.getByTestId('box-app').locator('a, button').all()) {
    const at = await button.boundingBox();
    assert.ok(at !== null && at.x + at.width <= 390, 'a control of a row is cut off');
  }
  await clean();
  const installed = await openStore(ground, { width: 390, view: 'installed', deployed: [jellyfin] });
  const pin = await installed.page.getByRole('button', { name: 'Pin Jellyfin' }).boundingBox();
  assert.ok(pin !== null && pin.x + pin.width <= 390, 'the pin on Installed is cut off');
  await installed.clean();
});

await browser.close();
await close();
finish();
