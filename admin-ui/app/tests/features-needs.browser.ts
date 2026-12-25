/* A feature that needs another one, on the Features pane: ordering parts in
 * LosOS Diagrams needs the edge's tunnel. Greyed with the reason while the
 * tunnel is off, a switch like any other once it is on. */

import type { Page, Route } from 'playwright';

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

enum Name {
  Ordering = 'lab.ordering.enable',
  Tunnel = 'edgeGateway.tunnel.enable',
  T3Code = 't3code.enable',
  Sharing = 'sharingMyStorage',
}

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const doc = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();

const settings = {
  sharingMyStorage: false,
  sharingLocally: false,
  hostName: 'mattbox',
  gpuEnable: false,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningApparmor: false,
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open(tunnel: boolean, sharing = false): Promise<{ page: Page; applies: string[] }> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const applies: string[] = [];
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, { ...settings, proxyEnable: tunnel, sharingMyStorage: sharing }));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/options', (route) => json(route, 200, {
    available: true,
    version: doc.version,
    options: doc.options.map((option: object) => ({ ...option, set: null })),
    stray: [],
    excluded: doc.excluded,
  }));
  await page.route('**/api/apply', (route) => {
    applies.push(route.request().postData() ?? '');
    return json(route, 202, { job: 'job-1', state: 'building' });
  });
  await page.addInitScript(() => window.sessionStorage.setItem('losos-token', 'a'.repeat(64)));
  await page.goto(`${origin}/settings/features`, { waitUntil: 'networkidle' });
  await page.getByTestId('features-pane').waitFor();
  return { page, applies };
}

const ordering = (page: Page) => page.locator(`[data-option="${Name.Ordering}"]`);

await check('ordering is greyed and names the tunnel while the tunnel is off', async () => {
  const { page } = await open(false);
  await ordering(page).waitFor();
  assert.equal(await ordering(page).locator('input[role="switch"]').isDisabled(), true);
  const text = await ordering(page).innerText();
  assert.ok(text.includes(Name.Tunnel), text);
  await page.close();
});

await check('with the tunnel on, ordering is switched on and Apply writes its line', async () => {
  const { page, applies } = await open(true);
  await ordering(page).waitFor();
  assert.equal(await ordering(page).locator('input[role="switch"]').isDisabled(), false);
  await ordering(page).locator('[data-slot="switch"]').click();
  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  for (let tries = 0; applies.length === 0 && tries < 100; tries++) await page.waitForTimeout(50);
  assert.ok(applies[0]?.includes(`losos.${Name.Ordering} = true;`), applies[0] ?? 'nothing was applied');
  await page.close();
});

await check('T3 Code follows what it needs up to disk sharing, and names that', async () => {
  const row = (page: Page) => page.locator(`[data-option="${Name.T3Code}"]`);
  const { page } = await open(false);
  await row(page).waitFor();
  assert.equal(await row(page).locator('input[role="switch"]').isDisabled(), true);
  const text = await row(page).innerText();
  assert.ok(text.includes(`losos.${Name.Sharing}`), text);
  await page.close();
  const shared = await open(false, true);
  await row(shared.page).waitFor();
  assert.equal(await row(shared.page).locator('input[role="switch"]').isDisabled(), false);
  await shared.page.close();
});

await browser.close();
await closeServer();
finish();
