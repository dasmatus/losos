/* The walk of no-waiting.browser.ts through Settings and the Store: none of
 * their pages shows a spinner, a placeholder or an empty page on a box whose
 * every answer is late, and one with several parts asks for them together. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { answerSettingsWalk } from './settings-walk-box.ts';
import { waitsSoFar, watchWaits } from './waiting-watch.ts';

enum Late {
  Ms = 300,
}

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

/* The everyday pages: where the sidebar leads, and what only that page says. */
const pages: readonly [string, string][] = [
  ['/apps', 'Your apps'],
  ['/storage', 'Add a disk'],
  ['/mesh', 'edge demo'],
  ['/settings/network', 'Your own domain'],
  ['/settings/users', 'Eva Mrkvova'],
  ['/settings/backup', 'mattbox-backups'],
];

async function open(path = '/') {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await answerSettingsWalk(page, Late.Ms);
  await watchWaits(page);
  await page.goto(origin + path);
  return { page, errors, context };
}

/** Press a page's entry, opening the sidebar's Settings group over it. */
async function go(page: Page, path: string): Promise<void> {
  const entry = page.getByRole('navigation').locator(`a[href="${path}"]`).first();
  if (path.startsWith('/settings') && !(await entry.isVisible())) {
    await page.getByRole('navigation').getByRole('button', { name: 'Settings', exact: true }).click();
  }
  await entry.click();
}

const shows = (page: Page, text: string) => page.locator('main').getByText(text).first();

await check('no page of Settings or the Store makes a person wait, the first time or the second', async () => {
  const { page, errors, context } = await open();
  await shows(page, 'Plans.md').waitFor();
  await waitsSoFar(page);
  for (const [path, text] of [...pages, ...pages]) {
    await go(page, path);
    await shows(page, text).waitFor();
    assert.deepEqual(await waitsSoFar(page), [], `${path} made the person wait`);
  }
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a page seen before is drawn with what the box said last, while the box says nothing', async () => {
  const { page, context } = await open('/settings/users');
  await shows(page, 'Eva Mrkvova').waitFor();
  await go(page, '/settings/backup');
  await shows(page, 'mattbox-backups').waitFor();
  await page.route('**/api/**', () => {});
  await go(page, '/settings/users');
  await shows(page, 'Eva Mrkvova').waitFor({ timeout: 1000 });
  await context.close();
});

await check('what a page needs is asked for together, not one answer after another', async () => {
  const { page, context } = await open();
  await shows(page, 'Plans.md').waitFor();
  const asked = new Map<string, number>();
  for (const path of ['settings', 'edge', 'domains', 'hidden']) {
    await page.route(`**/api/${path}`, async (route) => {
      if (!asked.has(path)) asked.set(path, performance.now());
      await route.fallback();
    });
  }
  await go(page, '/settings/network');
  await shows(page, 'Your own domain').waitFor();
  const times = [...asked.values()];
  assert.equal(times.length, 4, `asked only for ${[...asked.keys()].join(', ')}`);
  assert.ok(Math.max(...times) - Math.min(...times) < Late.Ms, 'one question waited for the answer to another');
  await context.close();
});

await browser.close();
await close();
finish();
