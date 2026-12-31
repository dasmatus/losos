/* LosOS Cloud looks like the box's other apps: the person's background
 * behind every one of its pages, the column, title, buttons and plain rows
 * LosOS Repos has, one New menu, and checkboxes on the
 * palette. All under the box's own Content-Security-Policy. */

import assert from './assert.ts';
import type { Page } from 'playwright';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function entry(id: number, name: string, dir = false) {
  return { id, path: name, name, dir, size: 600, mtime: 1_700_000_000, etag: `e${id}`, mime: '', favorite: false };
}

const listed = [entry(2, 'Papers', true), entry(3, 'talk.paperx'), entry(4, 'Letter.tmplt')];

async function open(path: string, width = 1680): Promise<{ page: Page; errors: string[]; close: () => Promise<void> }> {
  const context = await browser.newContext({ viewport: { width, height: 860 }, locale: 'en-US', reducedMotion: 'reduce' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => {
    if (m.text().includes('Content Security Policy')) errors.push(m.text());
  });
  const json = (body: unknown) => ({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
  await page.addInitScript(() => window.sessionStorage.setItem('losos-token', 'a'.repeat(64)));
  await shellRoutes(page);
  await page.route('**/api/look', (route) =>
    route.fulfill(json({ version: 1, background: { kind: 'shipped', name: 'pixels' }, veil: 60, widgets: [], shipped: ['pixels'] })),
  );
  await page.route('**/cloud/api/**', (route) => route.fulfill(json({})));
  await page.route(/\/cloud\/api\/files(\?path=|\/recent|\/favorites)/, (route) =>
    route.fulfill(json({ folder: entry(1, '', true), entries: listed })),
  );
  await page.route('**/cloud/api/trash', (route) =>
    route.fulfill(json({ days: 30, entries: [{ id: 9, name: 'old.txt', original: 'old.txt', dir: false, size: 4, deleted: 1_700_000_000 }] })),
  );
  await page.route('**/cloud/api/devices', (route) =>
    route.fulfill(json({ devices: [{ id: 1, name: 'Laptop', created: 1_700_000_000, lastUsed: 1_700_000_000 }] })),
  );
  const home = { id: 5, path: 'Home.md', size: 9, mtime: 1, etag: 'a', title: null, aliases: [], tags: [], links: [], private: false };
  await page.route('**/cloud/api/notes/vault**', (route) =>
    route.fulfill(json({ root: 'Notes', name: 'Notes', folderId: 7, notes: [home], canvases: [], files: [], folders: [] })),
  );
  await page.goto(`${origin}${path}`);
  return { page, errors, close: () => context.close() };
}

for (const [place, title] of [
  ['files', 'Files'],
  ['recent', 'Recent'],
  ['favorites', 'Favorites'],
  ['trash', 'Trash'],
  ['devices', 'Devices'],
] as const) {
  await check(`${title} has the person's background, the column and title of LosOS Repos, and plain rows`, async () => {
    const { page, errors, close } = await open(`/cloud/${place}`);
    await page.locator('.losos-shell > [data-pixel-field]').waitFor({ state: 'attached' });
    const heading = page.locator('main').getByRole('heading', { level: 1, name: title });
    await heading.waitFor();
    assert.equal(await heading.evaluate((el) => getComputedStyle(el).fontSize), '19px');
    const table = page.locator('main table');
    await table.waitFor();
    assert.equal(await page.locator('main [data-slot=card]').count(), 0, 'the list sits on a card');
    const column = await page.locator('main [data-page-column]').boundingBox();
    const room = await page.locator('main[class]').boundingBox();
    assert.equal(column?.width, 1152);
    assert.ok(Math.abs((column?.x ?? 0) * 2 + 1152 - (room?.x ?? 0) * 2 - (room?.width ?? 0)) <= 2, 'the column is not centred');
    assert.deepEqual(errors, []);
    await close();
  });
}

await check('Notes has the same head and column, and an open note more room', async () => {
  const { page, close } = await open('/cloud/notes');
  await page.locator('[data-page-column] [data-view-header] [data-new-note]').waitFor();
  const width = () => page.locator('[data-page-column]').evaluate((el) => el.getBoundingClientRect().width);
  assert.equal(await width(), 1152);
  await page.locator('[data-note-row="Home.md"] a').click();
  await page.waitForSelector('[data-note="Home.md"]');
  assert.ok((await width()) > 1152);
  await close();
});

await check('the page an app opens to sign in has the background too', async () => {
  const { page, close } = await open('/cloud/connect/abc');
  await page.locator('.losos-shell > [data-pixel-field]').waitFor({ state: 'attached' });
  await close();
});

await check('the files bar is New and Upload, and New lists what it makes and the templates', async () => {
  const { page, errors, close } = await open('/cloud/files');
  await page.locator('[data-entry="talk.paperx"]').waitFor();
  const buttons = page.locator('[data-view-header]').getByRole('button');
  assert.equal(await buttons.count(), 3);
  assert.equal((await page.locator('[data-new=menu]').boundingBox())?.height, 32);
  await page.locator('[data-new=menu]').click();
  await page.locator('[data-template="Letter.tmplt"]').waitFor();
  assert.deepEqual(
    (await page.getByRole('menuitem').allInnerTexts()).map((s) => s.trim()),
    ['New document', 'New presentation', 'New workbook', 'New diagram', 'New template', 'New folder', 'Letter'],
  );
  await page.locator('[data-new=folder]').click();
  await page.getByRole('dialog', { name: 'New folder' }).waitFor();
  await page.keyboard.press('Escape');
  const chooser = page.waitForEvent('filechooser');
  await page.locator('[data-upload-more]').click();
  await page.getByRole('menuitem', { name: 'Upload folder' }).click();
  await chooser;
  assert.deepEqual(errors, []);
  await close();
});

await check('a picked row ticks its box, and the box over all of them shows a dash until every row is picked', async () => {
  const { page, close } = await open('/cloud/files');
  const all = page.getByRole('checkbox', { name: 'Select all' });
  const dash = () => all.evaluate((el: HTMLInputElement) => el.indeterminate);
  await page.getByRole('checkbox', { name: 'Select talk.paperx' }).check();
  assert.equal(await dash(), true);
  await page.getByRole('checkbox', { name: 'Select Letter.tmplt' }).click({ modifiers: ['Shift'] });
  await page.getByRole('checkbox', { name: 'Select Papers' }).check();
  assert.equal(await dash(), false);
  assert.equal(await all.isChecked(), true);
  await all.uncheck();
  assert.equal(await page.locator('[data-selection]').count(), 0);
  await close();
});

await check('on a phone the files bar fits the window', async () => {
  const { page, close } = await open('/cloud/files', 390);
  await page.locator('[data-entry="talk.paperx"]').waitFor();
  assert.ok((await page.evaluate(() => document.documentElement.scrollWidth)) <= 390);
  await close();
});

await browser.close();
await closeServer();
finish();
