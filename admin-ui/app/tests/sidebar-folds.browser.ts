/* A fold of the sidebar stays the way the person left it when an answer
 * lands late. The bundle under the admin page's CSP, the Office folder's
 * answer held back until the fold has been closed. */

import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

// What the Hardware pane reads beside the shell's own answers.
const answers = {
  '/api/settings': { sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false, clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00' },
  '/api/state': { mode: 'local', sharing: false },
  '/api/status': { state: 'idle', progress: 0, message: '' },
  '/api/apps': { available: true, apps: [] },
  '/api/storage/disks': { disks: [] },
};

console.log('admin-ui sidebar fold checks');

await check('a fold closed while the page is still loading stays closed', async () => {
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
  const said = Promise.withResolvers<void>();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await shellRoutes(page);
  for (const [path, body] of Object.entries(answers)) {
    await page.route(`**${path}`, (route) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }));
  }
  await page.route('**/office/api/files', async (route) => {
    await said.promise;
    await route.fulfill({ status: 200, contentType: 'application/json', body: '[]' });
  });
  await page.goto(`${origin}/settings/hardware`);
  const nav = page.locator('nav');
  const settings = nav.getByRole('button', { name: 'Settings', exact: true, expanded: true });
  const closed = nav.getByRole('button', { name: 'Settings', exact: true, expanded: false });
  await settings.press('Enter');
  await closed.waitFor();
  said.resolve();
  // Documents is drawn only once the answer is in, so the tree has changed.
  await nav.getByRole('link', { name: 'Documents', exact: true }).waitFor();
  await page.waitForTimeout(300);
  assert.equal(await closed.count(), 1, 'the late answer opened the fold again');
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await closeServer();
finish();
