/* What the command palette can do, beside what it finds: the buttons of the
 * page on screen, what any app can start from any page (also across a page
 * load, into LosOS Cloud), and calls to the people of the box. The bundle
 * under the admin page's CSP, the box's answers stood in by page.route. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, SHELL_ME, shellRoutes } from './harness.ts';
import { openPalette } from './palette-open.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const root = { id: 1, path: '', name: '', dir: true, size: 0, mtime: 0, etag: 'root', mime: '', favorite: false };
const people = [
  { name: 'eva', userId: '@eva:mattbox.local', displayName: 'Eva Novak' },
  { name: 'jana', userId: '@jana:mattbox.local', displayName: 'Jana Biela' },
];
const settings = { sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false, clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00' };
const personal = { uri: 'personal', name: 'Personal', color: '#2563eb', count: 0, readOnly: false };

async function open(path: string, shared = ['cloud', 'contacts', 'calendar', 'chat', 'mail']) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await shellRoutes(page, { ...SHELL_ME, shared });
  await page.route('**/api/settings', (route) => json(route, 200, settings));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/apps', (route) => json(route, 200, { available: true, apps: [] }));
  await page.route('**/api/storage/disks', (route) => json(route, 200, { disks: [] }));
  await page.route('**/api/chat/people', (route) => json(route, 200, { people }));
  await page.route('**/cloud/api/**', (route) => {
    const at = new URL(route.request().url()).pathname;
    if (at === '/cloud/api/me') return json(route, 200, { login: 'notshared', name: 'Matus', email: '', used: 1, free: 99, product: 'LosOS Cloud' });
    if (at === '/cloud/api/files') return json(route, 200, { folder: root, entries: [] });
    if (at === '/cloud/api/calendar/calendars') return json(route, 200, { calendars: [personal] });
    if (at === '/cloud/api/calendar/events') return json(route, 200, { events: [] });
    return json(route, 404, { code: 'notFound' });
  });
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, errors };
}

const option = (page: Page, name: string | RegExp) => page.getByRole('listbox', { name: 'Results' }).getByRole('option', { name });
const dialog = (page: Page, name: string | RegExp) => page.getByRole('dialog', { name });
const waiting = (page: Page) => page.evaluate(() => window.sessionStorage.getItem('losos-task'));
const active = (page: Page) => page.locator('[role=option][aria-selected=true]');

console.log('admin-ui command palette actions');

await check('an app is started from a page of another one, and the focus is in its dialog', async () => {
  const { page, errors } = await open('/storage');
  const field = await openPalette(page);
  await field.fill('new event');
  await option(page, /^New event/).waitFor();
  // Its app is named beside it, and it is what Enter takes.
  assert.match(await active(page).innerText(), /New event\s+Calendar/);
  await page.keyboard.press('Enter');
  await page.waitForURL(`${origin}/calendar`);
  const asked = dialog(page, /New event/);
  await asked.waitFor();
  assert.equal(await asked.evaluate((el) => el.contains(document.activeElement)), true, 'the focus is not in the dialog');
  assert.equal(await waiting(page), null, 'the task is still waiting');
  await page.reload({ waitUntil: 'networkidle' });
  assert.equal(await dialog(page, /New event/).count(), 0, 'a reload started it again');
  assert.deepEqual(errors, []);
  await page.close();
});

await check('it crosses into LosOS Cloud, a page of its own, and there runs in place', async () => {
  const { page, errors } = await open('/');
  await (await openPalette(page)).fill('new folder');
  await option(page, /^New folder/).click();
  await page.waitForURL(`${origin}/cloud/files`);
  await dialog(page, /New folder/).waitFor();
  await page.keyboard.press('Escape');
  await dialog(page, /New folder/).waitFor({ state: 'detached' });
  await (await openPalette(page)).fill('new folder');
  assert.equal(await option(page, /^New folder/).count(), 1, 'the page and the list of tasks both offer it');
  await page.keyboard.press('Enter');
  await dialog(page, /New folder/).waitFor();
  assert.deepEqual(errors, []);
  await page.close();
});

await check('a new note waits until the notes have loaded, and only one is made', async () => {
  const { page, errors } = await open('/storage');
  const loaded = Promise.withResolvers<void>();
  const made: string[] = [];
  await page.route('**/cloud/api/notes/vault**', async (route) => {
    await loaded.promise;
    await json(route, 200, { root: 'Notes', name: 'Notes', folderId: 7, notes: [], canvases: [], files: [], folders: [] });
  });
  await page.route('**/cloud/api/files/content**', (route) => {
    if (route.request().method() !== 'PUT') return route.fulfill({ status: 200, contentType: 'text/markdown', headers: { etag: '"e"' }, body: '' });
    made.push(route.request().url());
    return json(route, 201, {});
  });
  await (await openPalette(page)).fill('new note');
  await option(page, /^New note/).click();
  await page.waitForURL(/\/cloud\/notes/);
  await page.waitForTimeout(500);
  assert.deepEqual(made, [], 'a note was made before the notes had loaded');
  loaded.resolve();
  await page.waitForURL(/note=Untitled/);
  assert.equal(made.length, 1);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('a task whose page never gets to it is dropped once the person does something', async () => {
  const { page } = await open('/storage');
  // The calendar answers late: the button is not there on arrival.
  let answer = (): void => {};
  const held = new Promise<void>((resolve) => (answer = resolve));
  await page.route('**/cloud/api/calendar/calendars', async (route) => {
    await held;
    await json(route, 200, { calendars: [personal] });
  });
  await (await openPalette(page)).fill('new event');
  await option(page, /^New event/).click();
  await page.waitForURL(`${origin}/calendar`);
  assert.notEqual(await waiting(page), null, 'nothing waits for the page');
  await page.mouse.click(1270, 850);
  assert.equal(await waiting(page), null, 'a click did not drop the task');
  // The palette fades out, and it is a dialog too: only a new one may count.
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  answer();
  await page.locator('[data-task="new-event"]:enabled').waitFor();
  // The palette is a dialog too, and may still be closing.
  await page.getByRole('listbox', { name: 'Results' }).waitFor({ state: 'detached' });
  assert.equal(await page.getByRole('dialog').count(), 0, 'the dropped task ran');
  await page.close();
});

await check('the buttons of the page are found and pressed; a switch is never what Enter takes', async () => {
  const { page, errors } = await open('/settings/security');
  // The palette reads the page's controls as it opens, so they come first.
  await page.locator('main input[role=switch]').first().waitFor({ state: 'attached' });
  let field = await openPalette(page);
  const here = page.getByRole('group', { name: 'On this page', exact: true });
  await here.waitFor();
  await field.fill('turn');
  const toggle = here.getByRole('option', { name: /^Turn on / }).first();
  await toggle.waitFor();
  assert.equal(await toggle.getAttribute('aria-selected'), 'false', 'Enter would turn something on');
  await page.goto(`${origin}/storage`, { waitUntil: 'networkidle' });
  field = await openPalette(page);
  await field.fill('add a disk');
  await option(page, /^Add a disk/).click();
  await dialog(page, /disk/i).waitFor();
  assert.deepEqual(errors, []);
  await page.close();
});

await check('">" lists what can be done and nothing else', async () => {
  const { page } = await open('/storage');
  const field = await openPalette(page);
  await field.fill('>');
  await page.getByRole('group', { name: 'Actions', exact: true }).waitFor();
  assert.equal(await page.getByRole('group', { name: 'Pages', exact: true }).count(), 0, 'pages are listed');
  await field.fill('> contact');
  assert.match(await active(page).innerText(), /New contact/);
  await page.close();
});

await check('people can be called by name, where the box has LosOS Chat', async () => {
  const { page } = await open('/');
  await page.route(/\/chat\/\?/, (route) => route.fulfill({ status: 200, contentType: 'text/html', body: '<title>chat</title>' }));
  await (await openPalette(page)).fill('video call eva');
  await option(page, 'Video call Eva Novak').waitFor();
  assert.deepEqual(await option(page, /./).allInnerTexts(), ['Video call Eva Novak']);
  await page.keyboard.press('Enter');
  await page.waitForURL(/\/chat\/\?with=%40eva%3Amattbox\.local&call=video/);
  await page.close();
  const without = await open('/', []);
  await (await openPalette(without.page)).fill('call eva');
  await without.page.getByText('Nothing matches').waitFor();
  await without.page.getByRole('combobox', { name: /^Search pages/ }).fill('new');
  assert.equal(await option(without.page, /^New (event|contact|folder)/).count(), 0, 'an app the box does not run is offered');
  await without.page.close();
});

await browser.close();
await closeServer();
finish();
