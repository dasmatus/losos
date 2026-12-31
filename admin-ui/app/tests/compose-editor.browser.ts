/* The editor of a Compose file: opened from a service that does not work,
 * checked while it is written, saved, and put back to the Store's. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { deployedApp, deployedService } from './deployed-fixtures.ts';
import { launch, runner, serve } from './harness.ts';
import { member, openStore, type OpenedStore } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

const broken = 'services:\n  service:\n    image: jellyfin/jellyfin:lost\n';
const worked = 'services:\n  service:\n    image: jellyfin/jellyfin:10\n';
const message = 'The image could not be downloaded.';
const jellyfin = deployedService('installed-2', 'Jellyfin', { state: 'failed', message });

interface Asked {
  method: string;
  path: string;
  body: { compose: string; files: Record<string, string>; revision?: string; release?: string; title?: string } | null;
}

/** The box's side: a file for each address, and a check that knows one rule. */
async function box({ page }: OpenedStore, source: object): Promise<Asked[]> {
  const asked: Asked[] = [];
  const answer = (route: Route): Promise<void> => {
    const request = route.request();
    const path = new URL(request.url()).pathname;
    const body = request.postData() === null ? null : (request.postDataJSON() as Asked['body']);
    asked.push({ method: request.method(), path, body });
    const refused = body?.compose.includes('privileged') === true ? 'The service web asks for privileged.' : null;
    const json = path.endsWith('/check') ? { problem: refused, port: 8096 } : source;
    return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(json) });
  };
  await page.route('**/api/store/installed/*/{compose,check}', answer);
  await page.route('**/api/apps/{check,compose,compose/*}', answer);
  return asked;
}

const service = { id: 'installed-2', name: 'Jellyfin', own: true, compose: broken, files: {}, revision: 'r1', worked: { compose: worked, files: {} } };
const editor = (page: Page) => page.locator('.cm-content').filter({ visible: true });
const save = (page: Page) => page.getByTestId('compose-save');
async function shot(page: Page, name: string): Promise<void> {
  if (Bun.env.SCREENSHOTS !== undefined) await page.screenshot({ path: `${Bun.env.SCREENSHOTS}/compose-${name}.png` });
}
/** Emptied first: Chromium itself puts a `style` on text typed over coloured
 *  text, which the policy refuses and the editor draws again anyway. */
async function retype(page: Page, text: string): Promise<void> {
  await editor(page).click();
  await page.keyboard.press('Control+a');
  await page.keyboard.press('Delete');
  await page.keyboard.insertText(text);
}

await check('a service that does not work is mended from its row', async () => {
  const opened = await openStore(ground, { deployed: [jellyfin] });
  const { page, clean } = opened;
  const asked = await box(opened, service);
  await page.getByRole('link', { name: 'Edit the Compose file of Jellyfin' }).click();
  await page.getByRole('heading', { name: 'Compose file of Jellyfin' }).waitFor();
  assert.match(await page.getByTestId('compose-failed').innerText(), /Jellyfin is not working\s+The image could not be downloaded/);
  assert.match(await editor(page).innerText(), /jellyfin:lost/);
  await shot(page, 'broken');
  await page.getByRole('button', { name: 'Load the version that worked' }).click();
  await editor(page).getByText('jellyfin:10').waitFor();
  await save(page).click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  const sent = asked.find((one) => one.method === 'POST' && one.path.endsWith('/compose'));
  assert.deepEqual(sent?.body, { compose: worked, files: {}, revision: 'r1' });
  assert.equal(new URL(page.url()).pathname, '/apps');
  await clean();
});

await check('an edit that did not start is told while the version before runs', async () => {
  const opened = await openStore(ground, { deployed: [{ ...jellyfin, state: 'running' }] });
  await box(opened, service);
  await opened.page.getByRole('link', { name: 'Edit the Compose file of Jellyfin' }).click();
  const told = /Jellyfin still runs its version from before.*\s+The image could not be downloaded/;
  assert.match(await opened.page.getByTestId('compose-failed').innerText(), told);
  await opened.clean();
});

await check('what the box refuses is said before it is saved', async () => {
  const opened = await openStore(ground, { deployed: [jellyfin] });
  const { page, clean } = opened;
  const asked = await box(opened, service);
  await page.getByRole('link', { name: 'Edit the Compose file of Jellyfin' }).click();
  await retype(page, 'services:\n  web:\n    image: a\n    privileged: true\n');
  const refused = page.getByTestId('compose-refused');
  await refused.waitFor();
  assert.match(await refused.innerText(), /The service web asks for privileged/);
  assert.ok(await save(page).isDisabled());
  await shot(page, 'refused');
  await retype(page, worked);
  await refused.waitFor({ state: 'detached' });
  assert.ok(await save(page).isEnabled());
  assert.ok(!asked.some((one) => one.method === 'POST' && one.path.endsWith('/compose')));
  await clean();
});

await check('files beside it are added, written and sent along', async () => {
  const opened = await openStore(ground, { deployed: [jellyfin] });
  const { page, clean } = opened;
  const asked = await box(opened, service);
  await page.getByRole('link', { name: 'Edit the Compose file of Jellyfin' }).click();
  await page.getByRole('button', { name: 'Add a file' }).click();
  await page.getByRole('textbox', { name: 'Name of the new file' }).fill('site/app.env');
  await page.keyboard.press('Enter');
  await page.getByRole('tab', { name: 'site/app.env', selected: true }).waitFor();
  await retype(page, 'A=1');
  await save(page).click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  const sent = asked.findLast((one) => one.method === 'POST' && one.path.endsWith('/compose'));
  assert.deepEqual(sent?.body?.files, { 'site/app.env': 'A=1' });
  await clean();
});

await check('a service goes back to the version of the Store after a question', async () => {
  const opened = await openStore(ground, { deployed: [jellyfin] });
  const { page, clean } = opened;
  const asked = await box(opened, service);
  await page.getByRole('link', { name: 'Edit the Compose file of Jellyfin' }).click();
  await page.getByRole('button', { name: "Use the Store's version" }).click();
  const dialog = page.getByRole('dialog', { name: 'Run Jellyfin as the Store has it?' });
  await dialog.getByRole('button', { name: "Use the Store's version" }).click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  assert.ok(asked.some((one) => one.method === 'DELETE' && one.path === '/api/store/installed/installed-2/compose'));
  await clean();
});

await check('a new app needs a name nobody has', async () => {
  const opened = await openStore(ground, { deployed: [deployedApp('notes', { name: 'Notes' })] });
  const { page, clean } = opened;
  const asked = await box(opened, { release: 'my-board', phase: 'installing' });
  await page.getByRole('link', { name: 'Add from Compose' }).click();
  await page.getByRole('heading', { name: 'Add a Compose app' }).waitFor();
  await retype(page, worked);
  await save(page).click();
  await page.getByText('Give the app a name with at least one letter.').waitFor();
  await page.getByLabel('Name', { exact: true }).fill('Notes');
  await save(page).click();
  await page.getByText('There is already an app called notes.').waitFor();
  await page.getByLabel('Name', { exact: true }).fill('Môj board 2');
  await page.getByText('There is already an app called notes.').waitFor({ state: 'detached' });
  await shot(page, 'new');
  await save(page).click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  const sent = asked.findLast((one) => one.path === '/api/apps/compose');
  assert.deepEqual(sent?.body, { compose: worked, files: {}, revision: 'new', release: 'moj-board-2', title: 'Môj board 2' });
  await clean();
});

await check('someone who is no administrator edits apps and no services', async () => {
  const { page, clean } = await openStore(ground, { me: member(), deployed: [deployedApp('notes', { name: 'Notes' }), jellyfin] });
  await page.getByRole('link', { name: 'Edit the Compose file of Notes' }).waitFor();
  assert.equal(await page.getByRole('link', { name: 'Edit the Compose file of Jellyfin' }).count(), 0);
  await clean();
});

await check('a phone fits the editor', async () => {
  const opened = await openStore(ground, { width: 390, deployed: [jellyfin] });
  const { page, clean } = opened;
  await box(opened, service);
  await page.getByRole('link', { name: 'Edit the Compose file of Jellyfin' }).click();
  await save(page).waitFor();
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), 'the page scrolls sideways');
  await shot(page, 'phone');
  await clean();
});

await browser.close();
await close();
finish();
