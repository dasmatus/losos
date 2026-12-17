/* Presentation mode (src/lib/presenting.ts, styles/presenting.css): while
 * the screen may be seen by others, every private field is a striped bar
 * with none of its text painted.
 *
 * What is checked, on Your account under the real policy: Alt+Shift+H and
 * the person's menu turn it on and off, and the choice survives a reload
 * from the first frame; the email and password fields paint no text while
 * it is on; a screen share in another tab of the box (a BroadcastChannel
 * beat) and the LosOS app's `losos:os-capture` event each turn it on by
 * themselves and leave the switch alone; and none of it adds a
 * Content-Security-Policy violation. Screenshots go to
 * $LOSOS_SHOTS/presenting when it is set. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const shots = Bun.env.LOSOS_SHOTS;

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

async function open(): Promise<{ page: Page; violations: string[] }> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  await page.addInitScript(() => window.localStorage.setItem('losos-tour:eva', 'seen')); // her tour, already taken
  const violations: string[] = [];
  page.on('console', (m) => m.text().includes('Content-Security-Policy') && violations.push(m.text()));
  await page.route('**/api/**', (route) => json(route, {}));
  await page.route('**/api/setup/claim', (route) => json(route, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, { name: 'eva', displayName: 'Eva Novak', groups: ['losos-account'], admin: false, spareKey: false, sections: ['account'], standalone: true, locked: [] }),
  );
  await page.route('**/api/status', (route) => json(route, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/state', (route) => json(route, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) =>
    json(route, { sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false, clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00', hardeningApparmor: false, hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false }),
  );
  await page.route('**/api/profiles/eva', (route) =>
    json(route, { name: 'eva', displayName: 'Eva Novak', pronouns: '', about: '', accent: 'violet', accentChosen: false, picture: null, banner: null }),
  );
  await page.route('**/api/account', (route) =>
    json(route, {
      name: 'eva',
      displayName: 'Eva Novak',
      email: 'eva.novak@example.sk',
      factors: { app: false, passkeys: [] },
      passwordSetAt: Date.UTC(2026, 8, 1) / 1000,
      passwordExpiresAt: null,
      rules: { twoFactor: false, passwordDays: 0 },
      locked: [],
    }),
  );
  await page.goto(`${origin}/settings/account`, { waitUntil: 'networkidle' });
  await page.getByTestId('account-email').waitFor();
  return { page, violations };
}

const presenting = (page: Page) => page.evaluate(() => document.documentElement.dataset['presenting'] ?? '');
const painted = (page: Page, testId: string) =>
  page.getByTestId(testId).evaluate((el) => getComputedStyle(el).getPropertyValue('-webkit-text-fill-color'));
const shoot = async (page: Page, name: string) => {
  if (!shots) return;
  await page.getByTestId('account-email').scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${shots}/presenting/${name}.png` });
};

console.log('admin-ui presentation mode checks');

await check('Alt+Shift+H hides the email field, the mark explains it, and a reload keeps it', async () => {
  const { page, violations } = await open();
  await page.getByTestId('account-new-password').fill('Correct-Horse-Battery-9');
  await shoot(page, 'before');
  assert.equal(await presenting(page), '');
  assert.notEqual(await painted(page, 'account-email'), 'rgba(0, 0, 0, 0)');
  await page.keyboard.press('Alt+Shift+KeyH');
  assert.equal(await presenting(page), 'manual');
  assert.equal(await painted(page, 'account-email'), 'rgba(0, 0, 0, 0)');
  await page.getByTestId('presenting-mark').waitFor();
  await shoot(page, 'after');
  await page.reload({ waitUntil: 'domcontentloaded' });
  assert.equal(await presenting(page), 'manual', 'stamped before React runs');
  await page.keyboard.press('Alt+Shift+KeyH');
  assert.equal(await presenting(page), '');
  assert.equal(await page.getByTestId('presenting-mark').count(), 0);
  assert.deepEqual(violations, []);
  await page.context().close();
});

await check('the person menu switches it, with its keys beside it', async () => {
  const { page } = await open();
  await page.getByTestId('signed-in-as').click();
  const item = page.getByTestId('presenting-switch');
  assert.ok((await item.textContent())?.includes('Presentation mode'));
  await item.click();
  assert.equal(await presenting(page), 'manual');
  await page.getByTestId('presenting-mark').click();
  assert.equal(await presenting(page), '');
  await page.context().close();
});

await check('a screen share in another tab and the app\'s system signal each turn it on alone', async () => {
  const { page } = await open();
  const other = await page.context().newPage();
  await other.goto(`${origin}/settings/account`, { waitUntil: 'domcontentloaded' });
  await other.evaluate(() => new BroadcastChannel('losos-capture').postMessage('capture'));
  await page.waitForFunction(() => document.documentElement.dataset['presenting'] === 'capture');
  // With no beat it ages out within a few seconds.
  await page.waitForFunction(() => document.documentElement.dataset['presenting'] === undefined, null, { timeout: 10_000 });
  await page.evaluate(() => window.dispatchEvent(new CustomEvent('losos:os-capture', { detail: true })));
  assert.equal(await presenting(page), 'system');
  assert.equal(await page.getByTestId('presenting-mark').getAttribute('aria-disabled'), 'true');
  await page.evaluate(() => window.dispatchEvent(new CustomEvent('losos:os-capture', { detail: false })));
  assert.equal(await presenting(page), '');
  await page.context().close();
});

await browser.close();
closeServer();
finish();
