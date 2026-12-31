/* Repairs with OpenCode in the Store: who has the button and when, what it
 * asks for, and what the page says of an attempt and of a limit. */

import assert from './assert.ts';
import { deployedApp, deployedService } from './deployed-fixtures.ts';
import { launch, runner, serve } from './harness.ts';
import { attempt, Moment, repairs } from './repairs-fixtures.ts';
import { member, openStore } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

const broken = deployedService('installed-2', 'Jellyfin', { state: 'failed', message: 'It ended by itself.' });
const notes = deployedApp('notes', { name: 'Notes' });

await check('a service that does not work can be repaired, one that runs cannot', async () => {
  const { page, repairs: box, asked, clean } = await openStore(ground, { deployed: [broken, notes], repairs: repairs() });
  const button = page.getByRole('button', { name: 'Repair Jellyfin' });
  await button.waitFor();
  assert.equal(await page.getByRole('button', { name: 'Repair Notes' }).count(), 0);
  box.running = { kind: 'service', id: 'installed-2' };
  await button.click();
  await page.getByRole('button', { name: 'Repairing…' }).waitFor();
  assert.deepEqual(asked, [{ kind: 'service', id: 'installed-2', lang: 'en' }]);
  await clean();
});

await check('there is no button while repairs or AI are off, and none for a member', async () => {
  for (const options of [{ repairs: repairs({ enabled: false }) }, { repairs: repairs(), me: member() }]) {
    const { page, clean } = await openStore(ground, { deployed: [broken], ...options });
    await page.getByTestId('box-app').first().waitFor();
    assert.equal(await page.getByRole('button', { name: 'Repair Jellyfin' }).count(), 0);
    assert.equal(await page.getByTestId('repairs').count(), 0);
    await clean();
  }
});

await check('an attempt says why, what changed and where it was read', async () => {
  const { page, clean } = await openStore(ground, { deployed: [], repairs: repairs({ attempts: [attempt()] }) });
  const row = page.getByTestId('repair');
  await row.waitFor();
  const text = await row.innerText();
  for (const part of ['Repaired', 'It works with the new settings.', 'The folder for its cache', 'Changed: variable JELLYFIN_CACHE_DIR']) {
    assert.ok(text.includes(part), `${part} in ${text}`);
  }
  const link = row.getByRole('link', { name: 'Source: jellyfin.org' });
  assert.equal(await link.getAttribute('target'), '_blank');
  await clean();
});

await check('a private image is named, with the promise that nothing was sent', async () => {
  const image = 'ghcr.io/example/private:1';
  const kept = attempt({ state: 'refused', code: 'needsAccount', image, cause: '', changes: [], sources: [], model: '' });
  const { page, clean } = await openStore(ground, { deployed: [broken], repairs: repairs({ attempts: [kept] }) });
  const text = await page.getByTestId('repair').innerText();
  assert.ok(text.includes(`${image} is private, or does not exist. Nothing about this service was sent to OpenCode.`), text);
  const edit = page.getByTestId('repair').getByRole('link', { name: 'Edit the Compose file of Jellyfin' });
  assert.match((await edit.getAttribute('href')) ?? '', /installed-2/);
  await clean();
});

await check('a limit says when the box asks again', async () => {
  const paused = { code: 'modelLimit', until: Moment.At };
  const { page, clean } = await openStore(ground, { deployed: [broken], repairs: repairs({ paused }) });
  const text = await page.getByTestId('repairs-paused').innerText();
  assert.match(text, /free models answers now\. They are at their limit, or did not respond\. The box asks again on (Dec 30|30 Dec)/);
  await clean();
});

await browser.close();
await close();
finish();
