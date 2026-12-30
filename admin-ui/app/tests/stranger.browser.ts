/* Pages opened by nobody the box knows: an unclaimed box, a signed-out
 * browser and one that asks while LosOS Login starts. None may ask an API
 * that only answers a signed-in person, which would refuse it with a 401. */

import type { Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

interface Box {
  claimed: boolean;
  /** What LosOS Login's state route answers; null while it starts. */
  session: { username: string } | null;
  /** Someone was signed in here before, and their session has ended. */
  returning?: boolean;
}

/** Opens `path` and gives the page and what the box refused with a 401. */
async function open(path: string, box: Box) {
  const context = await browser.newContext({ locale: 'en-US', serviceWorkers: 'block' });
  const page = await context.newPage();
  if (box.returning === true) {
    const who = { box: new URL(origin).host, user: 'matus', displayName: 'Matus', spareKey: false, admin: true, shared: ['chat', 'mail'] };
    await context.addInitScript((kept) => localStorage.setItem('losos.offline.who', kept), JSON.stringify(who));
  }
  const refused: string[] = [];
  const json = (route: Route, status: number, body: unknown) =>
    route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
  await page.route('**/api/**', (route) => {
    refused.push(new URL(route.request().url()).pathname);
    return json(route, 401, { error: 'unauthorized' });
  });
  await page.route('**/auth/api/**', (route) => (box.session === null ? json(route, 502, {}) : json(route, 200, { status: 'OK', data: box.session })));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: box.claimed, people: box.claimed }));
  // LosOS Repos tells anyone its version.
  await page.route('**/repos/api/v1/version', (route) => json(route, 200, { version: '1' }));
  await page.route('**/api/health', (route) => json(route, 200, { ok: true }));
  await page.goto(`${origin}${path}`, { waitUntil: 'load' });
  await page.waitForTimeout(2000);
  return { page, refused, stop: () => context.close() };
}

await check('first-time setup asks nothing that needs a sign-in', async () => {
  const { page, refused, stop } = await open('/', { claimed: false, session: null });
  assert.deepEqual(refused, []);
  assert.notEqual((await page.locator('body').innerText()).trim(), '');
  await stop();
});

for (const path of ['/', '/apps']) {
  await check(`a signed-out browser is offered the sign-in at ${path} without a refusal`, async () => {
    const { page, refused, stop } = await open(path, { claimed: true, session: { username: '' } });
    await page.getByRole('dialog').waitFor({ timeout: 10_000 });
    assert.deepEqual(refused, []);
    await stop();
  });
}

for (const path of ['/', '/apps', '/settings/look', '/calendar']) {
  await check(`a browser whose session has ended is offered the sign-in at ${path} without a refusal`, async () => {
    const { page, refused, stop } = await open(path, { claimed: true, session: { username: '' }, returning: true });
    await page.getByRole('dialog').waitFor({ timeout: 10_000 });
    assert.deepEqual(refused, []);
    await stop();
  });
}

await check('a page opened while LosOS Login starts asks nothing yet', async () => {
  const { page, refused, stop } = await open('/apps', { claimed: true, session: null });
  await page.getByRole('dialog').waitFor({ timeout: 10_000 });
  assert.deepEqual(refused, []);
  await stop();
});

await browser.close();
await closeServer();
finish();
