/* A page whose start-up script was lost on the way loads itself again
 * (src/lib/boot-retry.ts), once: the real dist/ under the admin policy, with
 * one of the page's files refused by the network. */

import assert from './assert.ts';
import { launch, runner, serve, shellRoutes, SHELL_ME } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

/** Open Cloud with one start-up file lost on the first `losses` loads. */
async function open(losses: number) {
  const context = await browser.newContext({ locale: 'en-US', serviceWorkers: 'block' });
  const page = await context.newPage();
  await shellRoutes(page, { ...SHELL_ME, shared: ['cloud'] });
  await page.route('**/cloud/api/**', (route) =>
    route.fulfill({ json: { login: 'matus', name: 'Matus', email: '', used: 1, free: 99, product: 'LosOS Cloud', entries: [] } }),
  );
  const html = await (await fetch(`${origin}/cloud/index.html`)).text();
  const file = /<link rel="modulepreload"[^>]* href="([^"]+)"/.exec(html)?.[1];
  assert.ok(file, 'the page names no file it loads first');
  const seen = { documents: 0 };
  page.on('request', (request) => {
    if (request.isNavigationRequest()) seen.documents += 1;
  });
  // Every request of one load is lost: the preload's and the import's.
  await page.route(`**${file}`, (route) => (seen.documents <= losses ? route.abort('aborted') : route.continue()));
  await page.goto(`${origin}/cloud/files`, { waitUntil: 'commit' });
  return { page, seen, stop: () => context.close() };
}

await check('a page that lost a start-up script loads itself again and draws', async () => {
  const { page, seen, stop } = await open(1);
  await page.getByRole('link', { name: 'Photos' }).first().waitFor({ timeout: 20_000 });
  assert.equal(seen.documents, 2);
  await stop();
});

await check('a page that keeps losing it reloads once and stops', async () => {
  const { page, seen, stop } = await open(Infinity);
  await page.waitForTimeout(3000);
  assert.equal(seen.documents, 2);
  await stop();
});

await browser.close();
await closeServer();
finish();
