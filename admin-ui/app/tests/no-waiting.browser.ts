/* Moving through the pages of a slow box never stops at a loading screen:
 * the page a person is on stays until the next one can be drawn, and a page
 * they have seen is drawn at once. Every answer of the box (walk-box.ts) is
 * a third of a second late, and every frame is looked at (waiting-watch.ts). */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { waitsSoFar, watchWaits } from './waiting-watch.ts';
import { answerWalk } from './walk-box.ts';

enum Late {
  Ms = 300,
}

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

/* The pages that keep what they have read, by their entry in the sidebar. */
const pages: readonly [string, string][] = [
  ['Mail', 'Photos from the lake'],
  ['Contacts', 'New contact'],
  ['Calendar', 'Personal'],
  ['Mesh CI', 'Boot faster'],
  ['Overview', 'Plans.md'],
];

async function open(path = '/', late: number = Late.Ms) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await answerWalk(page, late);
  await watchWaits(page);
  await page.goto(origin + path);
  return { page, errors, context };
}

const entry = (page: Page, name: string) => page.getByRole('navigation').getByRole('link', { name, exact: true }).first();

await check('no page of the walk shows a spinner, a placeholder or an empty page, the first time or the second', async () => {
  const { page, errors, context } = await open();
  await page.locator('main').getByText('Plans.md').waitFor();
  await waitsSoFar(page);
  for (const [name, text] of [...pages, ...pages]) {
    await entry(page, name).click();
    await page.locator('main').getByText(text).first().waitFor();
    assert.deepEqual(await waitsSoFar(page), [], `${name} made the person wait`);
  }
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the sidebar answers a click at once, while the page before stays', async () => {
  const { page, context } = await open();
  await page.locator('main').getByText('Plans.md').waitFor();
  // Straight to the link, with no pointer over it first to fetch it early.
  const [marked, still] = await entry(page, 'Mail').evaluate(async (link: HTMLElement) => {
    link.click();
    await new Promise(requestAnimationFrame);
    await new Promise(requestAnimationFrame);
    return [link.getAttribute('aria-current'), document.querySelector('main')?.textContent?.includes('Plans.md')];
  });
  assert.equal(marked, 'page');
  assert.equal(still, true);
  await page.locator('main').getByText('Photos from the lake').first().waitFor();
  await context.close();
});

await check('a page seen before is drawn without waiting for the box', async () => {
  const { page, context } = await open();
  await entry(page, 'Mail').click();
  await page.locator('main').getByText('Photos from the lake').first().waitFor();
  await entry(page, 'Calendar').click();
  await page.locator('main').getByText('Personal').first().waitFor();
  // From here the box says nothing at all.
  await page.route('**/api/mail**', () => {});
  await entry(page, 'Mail').click();
  await page.locator('main').getByText('Photos from the lake').first().waitFor({ timeout: 1000 });
  await context.close();
});

await check('a box that does not answer is said to, and the page opens once it does', async () => {
  const { page, context } = await open();
  await page.locator('main').getByText('Plans.md').waitFor();
  const answered = Promise.withResolvers<void>();
  await page.route('**/api/mail', async (route) => {
    await answered.promise;
    await route.fallback();
  });
  await entry(page, 'Mail').click();
  await page.locator('main').getByText('The box is not answering').waitFor({ timeout: 8000 });
  assert.ok(await entry(page, 'Calendar').isVisible(), 'the sidebar is gone');
  answered.resolve();
  await page.locator('main').getByText('Photos from the lake').first().waitFor();
  await context.close();
});

await check('someone signed in before gets the page at once; a session that is over still asks', async () => {
  const { page, context } = await open();
  await page.locator('main').getByText('Plans.md').waitFor();
  await page.route('**/api/me', () => {});
  await page.reload();
  await entry(page, 'Mail').waitFor({ timeout: 3000 });
  await page.route('**/api/me', (route) => route.fulfill({ status: 401, contentType: 'application/json', body: '{"error":"unauthorized"}' }));
  await page.reload();
  await page.getByRole('dialog').waitFor();
  await context.close();
});

await browser.close();
await close();
finish();
