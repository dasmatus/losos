/* Your account › This computer (src/screens/settings/this-computer-section.tsx):
 * the way from the box's pages to the LosOS app's setup page.
 *
 * What is checked: the app's window, which the app marks, shows it and its
 * button goes to the address the app takes; a browser shows none of it. */

import type { Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { toursSeen } from './tours-seen';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

const eva = { name: 'eva', displayName: 'Eva Novak' };

/* Eva on her Account pane, in the app's window or in a browser. */
async function open(app: boolean) {
  const context = await toursSeen(await browser.newContext({ viewport: { width: 1280, height: 900 } }));
  const page = await context.newPage();
  if (app) await page.addInitScript('window.__LOSOS_APP__ = { setUp: true }');
  await page.route('**/api/**', (route) => json(route, {}));
  await page.route('**/api/setup/claim', (route) => json(route, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, { ...eva, groups: [], admin: false, spareKey: false, sections: ['account'], standalone: true, locked: [] }),
  );
  await page.route('**/api/account', (route) =>
    json(route, {
      ...eva,
      email: 'eva@mattbox.local',
      factors: { app: false, passkeys: [] },
      passwordSetAt: null,
      passwordExpiresAt: null,
      rules: { twoFactor: false, passwordDays: 0 },
      locked: [],
    }),
  );
  await page.route('**/api/settings', (route) => json(route, { sharingMyStorage: false, hostName: 'mattbox' }));
  await page.route('**/api/profiles/eva', (route) => json(route, { ...eva, pronouns: '', about: '', accent: 'violet' }));
  await page.route('**/api/agents/grants', (route) => json(route, { write: false, admin: false, secure: false }));
  await page.goto(`${origin}/settings/account`);
  await page.getByTestId('account-agents').waitFor();
  return { page, section: page.getByTestId('account-this-computer'), close: () => context.close() };
}

await check('the app shows the way to its setup page', async () => {
  const { page, section, close } = await open(true);
  const asked = page.waitForRequest('**/losos-app/setup');
  await section.getByRole('button', { name: 'Set up this computer' }).click();
  assert.equal(new URL((await asked).url()).pathname, '/losos-app/setup');
  await close();
});

await check('a browser shows none of it', async () => {
  const { section, close } = await open(false);
  assert.equal(await section.count(), 0);
  await close();
});

await browser.close();
await closeServer();
finish();
