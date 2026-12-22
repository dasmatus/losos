/* The sites people read without the sidebar, a knowledge base (/kb/) and a
 * wiki space (/wiki/), stand on the background the rest of the box has: the
 * reader's own when they are signed in, the pixels for a stranger. What
 * they read is on a panel, never on the moving pixels themselves. */

import assert from './assert.ts';
import type { Page, Route } from 'playwright';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

type Reader = 'pixels' | 'picture' | 'plain' | 'stranger';

const garden = {
  root: '', name: 'Garden', folderId: 7, canvases: [], files: [], folders: [],
  notes: [{ id: 1, path: 'Beds.md', size: 9, mtime: 1, etag: 'a', title: null, aliases: [], tags: [], links: [], private: false }],
};
const updated = { sha: 'a', author: 'Matus', date: '2026-06-01T10:00:00Z', subject: 'Beds' };

function lookOf(reader: Reader) {
  const background = reader === 'plain' ? { kind: 'none' } : { kind: 'shipped', name: reader === 'picture' ? 'tide' : 'pixels' };
  return { version: 1, background, veil: 60, widgets: [], shipped: ['tide', 'pixels'] };
}

async function open(path: string, reader: Reader, width = 1440): Promise<{ page: Page; errors: string[]; close: () => Promise<void> }> {
  const context = await browser.newContext({ viewport: { width, height: 900 }, locale: 'en-US', reducedMotion: 'reduce' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => {
    if (m.text().includes('Content Security Policy')) errors.push(m.text());
  });
  const json = (body: unknown, status = 200) => (route: Route) =>
    route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
  await shellRoutes(page);
  await page.route('**/api/look', json(lookOf(reader)));
  if (reader === 'stranger') await page.route(/\/api\/(me|look)$/, json({ error: 'unauthorized' }, 401));
  await page.route('**/kb/api/garden/site', json({ slug: 'garden', title: 'Garden', audience: 'anyone', vault: garden }));
  await page.route('**/kb/api/garden/note**', (route) => route.fulfill({ status: 200, contentType: 'text/markdown', body: 'Dig *deep*.' }));
  await page.route('**/repos/api/v1/user', json({ message: 'no' }, 401));
  await page.route('**/repos/api/v1/repos/eva/garden/wiki', json({ exists: true, writable: false, home: 'Home', pages: [{ name: 'Home', title: 'Home' }] }));
  await page.route('**/repos/api/v1/repos/eva/garden/wiki/pages/Home', json({
    name: 'Home', title: 'Home', text: 'Dig *deep*.', sha: 'a', updated, history: [], sidebar: null, sidebar_page: null, footer: null, footer_page: null,
  }));
  await page.goto(`${origin}${path}`);
  return { page, errors, close: () => context.close() };
}

const field = (page: Page) => page.locator('.losos-shell > [data-pixel-field]');

for (const [site, path, words] of [
  ['a knowledge base', '/kb/garden/', '[data-kb-reader] .note-body'],
  ['a wiki space', '/wiki/eva/garden/', '[data-wiki-page]'],
] as const) {
  for (const reader of ['pixels', 'stranger'] as const) {
    await check(`${site} stands on the pixels for ${reader === 'stranger' ? 'a stranger' : 'a person who chose them'}`, async () => {
      const { page, errors, close } = await open(path, reader);
      await field(page).waitFor({ state: 'attached' });
      const text = page.locator(words);
      await text.getByText('deep').waitFor();
      const panel = text.locator('xpath=ancestor::*[@data-slot="card"]');
      assert.equal(await panel.count(), 1, 'the words are not on one panel');
      assert.match(await panel.evaluate((el) => getComputedStyle(el).backdropFilter), /blur/);
      assert.deepEqual(errors, []);
      await close();
    });
  }

  await check(`${site} keeps a signed-in reader's own background`, async () => {
    const picture = await open(path, 'picture');
    await picture.page.locator('html.has-bg').waitFor();
    await picture.page.locator(words).waitFor();
    assert.equal(await field(picture.page).count(), 0);
    await picture.close();
    const plain = await open(path, 'plain');
    await plain.page.locator(words).waitFor();
    await plain.page.waitForLoadState('networkidle');
    assert.equal(await field(plain.page).count(), 0);
    await plain.close();
  });

  await check(`${site} fits a phone`, async () => {
    const { page, close } = await open(path, 'stranger', 390);
    await page.locator(words).waitFor();
    assert.ok((await page.evaluate(() => document.documentElement.scrollWidth)) <= 390);
    await close();
  });
}

await browser.close();
await closeServer();
finish();
