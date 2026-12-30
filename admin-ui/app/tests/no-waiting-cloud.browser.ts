/* Moving through LosOS Cloud on a slow box never stops at a loading screen:
 * the folder or the page before stays until the next can be drawn, and one
 * seen before is drawn at once. As no-waiting.browser.ts, for the pages
 * under /cloud/, in the shell and in Cloud's own document. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { answerCloud } from './cloud-box.ts';
import { launch, routeWebSocket, runner, serve } from './harness.ts';
import { waitsSoFar, watchWaits } from './waiting-watch.ts';
import { answerWalk } from './walk-box.ts';
import { yroom } from './yroom.ts';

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
  const room = yroom('# Trip plan\n');
  await routeWebSocket(page, /\/cloud\/api\/collab\/ws/, (ws) => room.connect(ws, 'one'));
  await watchWaits(page);
  await page.goto(origin + path);
  const done = async () => {
    await context.close();
    room.close();
  };
  return { page, errors, done };
}

const main = (page: Page, text: string) => page.locator('main').getByText(text).first();
const place = (page: Page, to: string) => page.locator(`nav a[href="/cloud/${to}"]`).first();

/* Every place of Cloud in the sidebar, and what it draws. */
const places: readonly [string, string][] = [
  ['files', 'Holiday'],
  ['notes', 'Home'],
  ['shared', 'Nothing shared'],
  ['recent', 'Plans.md'],
  ['favorites', 'Letter.md'],
  ['photos', 'June 2026'],
  ['trash', 'Old.txt'],
  ['devices', 'Laptop'],
];

for (const [from, first] of [['/', 'Plans.md'], ['/cloud/files', 'Holiday']] as const) {
  await check(`no place of Cloud makes a person wait, the first time or the second (from ${from})`, async () => {
    const { page, errors, done } = await open(from);
    await main(page, first).waitFor();
    // What the page load itself takes is not a move between pages.
    await waitsSoFar(page);
    if (from === '/') {
      await page.locator('nav a[href="/cloud/files"]').first().click();
      await main(page, 'Holiday').waitFor();
    }
    for (const [to, text] of [...places, ...places]) {
      await place(page, to).click();
      await main(page, text).waitFor();
      assert.deepEqual(await waitsSoFar(page), [], `${to} made the person wait`);
    }
    assert.deepEqual(errors, []);
    await done();
  });
}

await check('a folder stays until the one inside it is read, and is back at once', async () => {
  const { page, done } = await open('/cloud/files');
  await main(page, 'Holiday').waitFor();
  await waitsSoFar(page);
  const row = page.locator('[data-files] a', { hasText: 'Holiday' });
  const still = await row.evaluate(async (link: HTMLElement) => {
    link.click();
    for (let frame = 0; frame < 5; frame += 1) await new Promise(requestAnimationFrame);
    return document.querySelector('main')?.textContent?.includes('Plans.md');
  });
  assert.equal(still, true, 'the folder before was taken away');
  await main(page, 'Beach.jpg').waitFor();
  await page.locator('[data-files] a', { hasText: 'Alps' }).click();
  await main(page, 'Hut.txt').waitFor();
  // From here the box says nothing at all.
  await page.route('**/cloud/api/files?**', () => {});
  await page.goBack();
  await main(page, 'Beach.jpg').waitFor({ timeout: 1000 });
  assert.deepEqual(await waitsSoFar(page), []);
  await done();
});

await check('a folder that is gone says so in its place', async () => {
  const { page, done } = await open('/cloud/files');
  await main(page, 'Holiday').waitFor();
  await page.route('**/cloud/api/files?path=Holiday', (route) =>
    route.fulfill({ status: 404, contentType: 'application/json', body: '{"error":"no such file","code":"notFound"}' }));
  await page.locator('[data-files] a', { hasText: 'Holiday' }).click();
  await page.locator('main [role=alert]').waitFor();
  assert.ok(await place(page, 'trash').isVisible(), 'the sidebar is gone');
  await done();
});

await check('a document opens with its text in it, from its row and from a link of another app', async () => {
  const { page, errors, done } = await open('/cloud/files');
  await main(page, 'Letter.md').waitFor();
  await waitsSoFar(page);
  for (const at of ['/cloud/edit/23', '/cloud/open/24', '/cloud/office/23']) {
    await page.evaluate((href) => {
      const link = document.createElement('a');
      link.href = href;
      link.textContent = href;
      document.querySelector('main')?.append(link);
    }, at);
    await page.getByText(at, { exact: true }).click();
    await page.getByText('Trip plan').first().waitFor();
    const waited = await waitsSoFar(page);
    assert.deepEqual(waited, [], `${JSON.stringify(waited)} ${at} made the person wait`);
    await page.goBack();
    await main(page, 'Letter.md').waitFor();
    await waitsSoFar(page);
  }
  assert.deepEqual(errors, []);
  await done();
});

await browser.close();
await close();
finish();
