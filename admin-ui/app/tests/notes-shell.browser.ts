/* Notes in the box's one sidebar and one search (src/cloud/notes/sidebar-*,
 * src/palette/notes.ts). Notes folds out under Cloud with the vault's
 * graph, tags, folders and notes, on its own page and on every other; the
 * page itself is a list like LosOS Repos, with no panel or search of its
 * own; and the search finds notes by name, by text and by tag. The real
 * dist/ under the admin policy, with the box's API stubbed. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes, SHELL_ME } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) => route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const note = (id: number, path: string, tags: string[] = []) => ({ id, path, size: 9, mtime: id, etag: 'e', title: null, aliases: [], tags, links: [], private: false });
const garden = [note(1, 'Home.md'), note(2, 'Pests/Aphids.md', ['pests']), note(3, 'Pests/Slugs.md', ['pests']), note(4, 'Tomatoes.note', ['crops'])];
const vaultOf = (root: string, notes: unknown[]) => ({ root, name: root, folderId: 7, notes, canvases: [], files: [], folders: ['Pests', 'pictures'] });

/** `vaults`: the notes in each vault the box has; any other is a 404. */
async function open(path: string, vaults: Record<string, unknown[]> = { Notes: garden }, viewport = { width: 1440, height: 900 }) {
  const context = await browser.newContext({ viewport, locale: 'en-US' });
  const page = await context.newPage();
  await shellRoutes(page, { ...SHELL_ME, shared: ['cloud'] });
  const made: string[] = [];
  const violations: string[] = [];
  page.on('console', (m) => /Content Security Policy/.test(m.text()) && violations.push(m.text()));
  page.on('pageerror', (e) => violations.push(String(e.stack)));
  // What the admin pages ask for, as an idle box answers it.
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/apps', (route) => json(route, 200, { available: true, apps: [] }));
  await page.route('**/api/cloud/text**', (route) =>
    json(route, 200, { available: true, partial: false, hits: [
      { path: 'Notes/Pests/Aphids.md', snippet: ['Ladybirds eat ', 'aphids'] },
      { path: 'Elsewhere/pest log.md', snippet: ['more ', 'aphids'] },
    ] }),
  );
  await page.route('**/cloud/api/**', (route) => {
    const url = new URL(route.request().url());
    const call = url.pathname.slice('/cloud/api'.length);
    const root = url.searchParams.get('path') ?? '';
    if (call === '/me') return json(route, 200, { login: 'matus', name: 'Matus', email: '', used: 1, free: 99, product: 'LosOS Cloud' });
    if (call === '/notes/vault') return root in vaults ? json(route, 200, vaultOf(root, vaults[root]!)) : json(route, 404, { code: 'notFound' });
    if (call === '/notes/search') {
      const found = /aphids|ladybirds/i.test(url.searchParams.get('q') ?? '');
      return json(route, 200, { hits: found ? [{ path: 'Pests/Aphids.md', line: 2, text: 'Ladybirds eat aphids' }] : [] });
    }
    if (call === '/collab/doc') return json(route, 200, { id: 1, name: 'Home.md', me: { name: 'matus', address: 'matus' } });
    if (call === '/files/folder') {
      made.push(route.request().postData() ?? '');
      return json(route, 201, {});
    }
    if (call === '/files/content' && route.request().method() === 'PUT') {
      made.push(root);
      return json(route, 201, {});
    }
    if (call === '/files/content') return route.fulfill({ status: 200, contentType: 'text/markdown', headers: { etag: '"e"' }, body: '# A note\n' });
    return json(route, 200, {});
  });
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, context, made, violations };
}

const side = (page: Page) => page.getByRole('navigation', { name: 'Sections' }).or(page.locator('[data-slot="sidebar"]')).first();
const marked = (page: Page) => side(page).locator('a[aria-current="page"]').allInnerTexts();
const search = async (page: Page, query: string) => {
  await page.keyboard.press('Control+Shift+P');
  const field = page.getByRole('combobox', { name: /^Search pages/ });
  await field.waitFor();
  if (query !== '') await field.fill(query);
};

await check('the Notes page lists the notes, with no panel or search of its own', async () => {
  const { page, context, violations } = await open('/cloud/notes');
  await page.waitForSelector('[data-note-row]');
  assert.deepEqual(await page.locator('[data-note-row]').evaluateAll((rows) => rows.map((r) => r.getAttribute('data-note-row'))), ['Tomatoes.note', 'Pests/Slugs.md', 'Pests/Aphids.md', 'Home.md']);
  assert.equal(await page.locator('main input[type="search"]').count(), 0);
  assert.equal(await page.locator('[data-new-note]').count(), 1);
  assert.equal(await page.locator('main [data-vault-tree]').count(), 0);
  await page.click('[data-note-row="Home.md"] a');
  await page.waitForSelector('[data-note="Home.md"]');
  assert.equal(await page.locator('[data-new-note]').count(), 1);
  assert.deepEqual(violations, []);
  await context.close();
});

await check('Notes folds out under Cloud, and only the row on screen is marked', async () => {
  const { page, context } = await open('/cloud/notes');
  await page.waitForSelector('[data-notes-fold] [data-tree-note="Home.md"]');
  assert.deepEqual(await marked(page), ['Notes']);
  assert.equal(await page.locator('[data-tree-folder="pictures"]').count(), 0, 'a folder without notes is listed');
  await page.click('[data-tree-folder="Pests"]');
  await page.click('[data-tree-note="Pests/Slugs.md"]');
  await page.waitForSelector('[data-note="Pests/Slugs.md"]');
  assert.deepEqual(await marked(page), ['Slugs']);
  await page.click('[data-tags-fold]');
  await page.click('[data-tag-row="pests"]');
  await page.waitForSelector('[data-tag-view="pests"] [data-note-row="Pests/Aphids.md"]');
  assert.equal((await marked(page)).length, 1);
  await page.click('[data-graph-button]');
  await page.waitForSelector('[data-vault-graph]');
  assert.deepEqual(await marked(page), ['Graph']);
  await context.close();
});

await check('the same notes are in the sidebar of the admin pages', async () => {
  const { page, context, made } = await open('/wikis');
  await side(page).getByRole('button', { name: /Cloud/ }).click();
  await page.locator('[data-notes-fold]').getByRole('button', { name: /Notes/ }).click();
  await page.click('[data-tree-note="Tomatoes.note"]');
  await page.waitForURL(/\/cloud\/notes\?vault=Notes&note=Tomatoes\.note$/);
  assert.deepEqual(made, []);
  await context.close();
});

await check('without a Notes folder the admin pages say so and make none', async () => {
  const { page, context, made } = await open('/wikis', {});
  await side(page).getByRole('button', { name: /Cloud/ }).click();
  await page.locator('[data-notes-fold]').getByRole('button', { name: /Notes/ }).click();
  await page.locator('[data-notes-fold]').getByText('No notes yet').waitFor();
  assert.deepEqual(made, []);
  await context.close();
});

await check('another vault is named, and stays open on the next page until it is gone', async () => {
  const vaults: Record<string, unknown[]> = { Notes: garden, Kitchen: [note(9, 'Bread.md')] };
  const { page, context } = await open('/cloud/notes?vault=Kitchen', vaults);
  await page.waitForSelector('[data-tree-note="Bread.md"]');
  assert.equal(await page.textContent('[data-note-title]'), 'Kitchen');
  await page.locator('[data-vault-tree]').getByRole('link', { name: 'Kitchen' }).waitFor();
  const unfold = async () => {
    await page.goto(`${origin}/wikis`);
    await side(page).getByRole('button', { name: /Cloud/ }).click();
    await page.locator('[data-notes-fold]').getByRole('button', { name: /Notes/ }).click();
  };
  await unfold();
  await page.waitForSelector('[data-tree-note="Bread.md"]');
  delete vaults['Kitchen'];
  await unfold();
  await page.waitForSelector('[data-tree-note="Home.md"]');
  await context.close();
});

await check('the search finds notes by name, text and tag, and lists each once', async () => {
  const { page, context } = await open('/cloud/notes');
  await page.waitForSelector('[data-note-row]');
  await search(page, '');
  const rows = page.locator('[role="option"][data-group="notes"]');
  await rows.first().waitFor();
  assert.match(await rows.first().innerText(), /Tomatoes/);
  await page.keyboard.type('ladybirds');
  await page.locator('[role="option"][data-group="notes"] mark').waitFor();
  assert.match(await rows.innerText(), /Aphids[\s\S]*Ladybirds eat aphids/);
  // The same file from the cloud's text index is not listed again.
  const text = page.locator('[role="option"][data-group="text"]');
  await text.first().waitFor();
  assert.deepEqual((await text.allInnerTexts()).map((row) => row.split('\n')[0]), ['pest log.md']);
  await page.getByRole('combobox', { name: /^Search pages/ }).fill('#pes');
  await page.getByRole('option', { name: /#pests/ }).click();
  await page.waitForSelector('[data-tag-view="pests"]');
  await context.close();
});

await check('from another page the search opens a note, and New note is an action of Notes', async () => {
  const { page, context, made } = await open('/wikis');
  await search(page, 'slugs');
  await page.locator('[role="option"][data-group="notes"]', { hasText: 'Slugs' }).click();
  await page.waitForSelector('[data-note="Pests/Slugs.md"]');
  await search(page, 'new note');
  await page.locator('[role="option"][data-group="here"]', { hasText: 'New note' }).click();
  await page.waitForFunction(() => location.search.includes('view=edit'));
  assert.deepEqual(made, ['Notes/Pests/Untitled.note']);
  await context.close();
});

await check('at exactly 1280 pixels the note is still drawn beside the editor', async () => {
  const { page, context } = await open('/cloud/notes?vault=Notes&note=Home.md&view=edit');
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.locator('[data-note-preview]').waitFor({ timeout: 10_000 });
  await context.close();
});

await check('a menu closed after a right click leaves the focus off the logo', async () => {
  const { page, context } = await open('/cloud/notes');
  await page.locator('[data-note-row] td').last().click({ button: 'right' });
  await page.locator('[data-slot="context-menu"]').waitFor();
  await page.keyboard.press('Escape');
  await page.locator('[data-slot="context-menu"]').waitFor({ state: 'detached' });
  assert.equal(await page.evaluate(() => document.activeElement?.closest('[data-slot="sidebar"]') === null), true);
  await context.close();
});

await browser.close();
await closeServer();
finish();
