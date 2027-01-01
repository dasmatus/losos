/* LosOS Cloud is a screen of the shell: going to it from another page of the
 * box and back loads no page. A page load of an address under /cloud/ still
 * gets Cloud's own document (modules/cloud.nix). */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { answerCloud } from './cloud-box.ts';
import { launch, runner, serve } from './harness.ts';
import { answerWalk } from './walk-box.ts';

enum Late {
  Ms = 300,
}

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

async function open(path: string) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await answerWalk(page, Late.Ms);
  await answerCloud(page, Late.Ms);
  await page.goto(origin + path);
  // A page load would lose the mark.
  await page.evaluate(() => { (window as unknown as { mark: boolean }).mark = true; });
  return { page, errors, context };
}

const marked = (page: Page) => page.evaluate(() => (window as unknown as { mark?: boolean }).mark === true);
const entry = (page: Page, name: string) => page.getByRole('navigation').getByRole('link', { name, exact: true }).first();
const main = (page: Page, text: string) => page.locator('main').getByText(text).first();

await check('the sidebar goes to Cloud and back in the same document', async () => {
  const { page, errors, context } = await open('/');
  await main(page, 'Plans.md').waitFor();
  await page.locator('nav a[href="/cloud/files"], nav a[href="/cloud/"], nav a[href="/cloud"]').first().click();
  await page.waitForURL('**/cloud/files');
  await main(page, 'Holiday').waitFor();
  assert.ok(await marked(page), 'the page was loaded again');
  await page.locator('[data-usage]').waitFor();
  await entry(page, 'Mail').click();
  await main(page, 'Photos from the lake').waitFor();
  assert.equal(await page.locator('[data-usage]').count(), 0);
  await page.goBack();
  await main(page, 'Holiday').waitFor();
  assert.ok(await marked(page), 'the page was loaded again');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a plain link to Cloud on another page is caught, and a new tab is not', async () => {
  const { page, context } = await open('/');
  await main(page, 'Plans.md').waitFor();
  await page.evaluate(() => {
    const link = document.createElement('a');
    link.href = '/cloud/trash';
    link.textContent = 'Plain link';
    document.querySelector('main')?.append(link);
  });
  const [tab] = await Promise.all([
    context.waitForEvent('page'),
    page.getByText('Plain link').click({ modifiers: ['ControlOrMeta'] }),
  ]);
  await tab.close();
  assert.equal(new URL(page.url()).pathname, '/');
  await page.getByText('Plain link').click();
  await main(page, 'Old.txt').waitFor();
  assert.ok(await marked(page), 'the page was loaded again');
  await context.close();
});

await check('a page load of a deep link opens it in the document of Cloud', async () => {
  const { page, errors, context } = await open('/cloud/files/Holiday');
  await main(page, 'Beach.jpg').waitFor();
  assert.equal(await page.title(), 'LosOS Cloud');
  // From there the rest of the box is a page load, and inside Cloud nothing is.
  await page.locator('nav a[href="/cloud/trash"]').first().click();
  await main(page, 'Old.txt').waitFor();
  assert.ok(await marked(page), 'Trash loaded the page again');
  await entry(page, 'Mail').click();
  await main(page, 'Photos from the lake').waitFor();
  assert.ok(!(await marked(page)), 'Mail opened in the document of Cloud');
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await close();
finish();
