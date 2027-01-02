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
  Giphy = 'chat.gifs.giphy.enable',
  GiphyKey = 'chat.gifs.giphy.key',
  Hive = 'hivemind.enable',
  Mail = 'mail.enable',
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

const reach = { lanSearched: true, configuredUrl: null, checkedAt: 1, edges: [], official: false };

async function open(tunnel: boolean, sharing = false, edge: object = { reachable: true }, set: Record<string, string> = {}, locally = false): Promise<{ page: Page; applies: string[] }> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const applies: string[] = [];
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, { ...settings, proxyEnable: tunnel, sharingMyStorage: sharing, sharingLocally: locally }));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/edge', (route) => json(route, 200, { ...reach, ...edge }));
  await page.route('**/api/options', (route) => json(route, 200, {
    available: true,
    version: doc.version,
    options: doc.options.map((option: { name: string }) => ({ ...option, set: set[option.name] ?? null })),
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

const t3Code = (page: Page) => page.locator(`[data-option="${Name.T3Code}"]`);

await check('T3 Code follows what it needs up to disk sharing, and names that', async () => {
  const { page } = await open(false);
  await t3Code(page).waitFor();
  assert.equal(await t3Code(page).locator('input[role="switch"]').isDisabled(), true);
  const text = await t3Code(page).innerText();
  assert.ok(text.includes(`losos.${Name.Sharing}`), text);
  await page.close();
  const shared = await open(false, true);
  await t3Code(shared.page).waitFor();
  assert.equal(await t3Code(shared.page).locator('input[role="switch"]').isDisabled(), false);
  await shared.page.close();
});

await check('T3 Code cannot be turned on with no edge in reach, and says so', async () => {
  for (const [edge, words] of [
    [{ reachable: false }, 'Needs an edge gateway in reach.'],
    [{ reachable: false, edgeless: true }, 'This box runs without an edge, so that stays off.'],
  ] as const) {
    const { page } = await open(false, true, edge);
    await t3Code(page).getByText(words).waitFor();
    assert.equal(await t3Code(page).locator('input[role="switch"]').isDisabled(), true);
    await page.close();
  }
});

await check('T3 Code that is on can be turned off with no edge in reach', async () => {
  const { page, applies } = await open(false, true, { reachable: false }, { [Name.T3Code]: 'true' });
  await t3Code(page).waitFor();
  await page.waitForTimeout(300);
  assert.equal(await t3Code(page).locator('input[role="switch"]').isDisabled(), false);
  await t3Code(page).locator('[data-slot="switch"]').click();
  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  for (let tries = 0; applies.length === 0 && tries < 100; tries++) await page.waitForTimeout(50);
  assert.ok(applies.length === 1 && !applies[0]?.includes(`losos.${Name.T3Code} = true;`), applies[0] ?? 'nothing was applied');
  await page.close();
});

const giphy = (page: Page) => page.locator(`[data-option="${Name.Giphy}"]`);

await check('GIPHY waits for its key, and names it', async () => {
  const { page } = await open(true);
  await giphy(page).waitFor();
  assert.equal(await giphy(page).locator('input[role="switch"]').isDisabled(), true);
  const text = await giphy(page).innerText();
  assert.ok(text.includes(`Needs losos.${Name.GiphyKey}, which is empty.`), text);
  await page.close();
  const keyed = await open(true, false, {}, { [Name.GiphyKey]: '"abc123"' });
  await giphy(keyed.page).waitFor();
  assert.equal(await giphy(keyed.page).locator('input[role="switch"]').isDisabled(), false);
  await keyed.page.close();
});

await check('GIPHY that is on without a key can be turned off', async () => {
  const { page, applies } = await open(true, false, {}, { [Name.Giphy]: 'true' });
  await giphy(page).locator('[data-slot="switch"]').click();
  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  for (let tries = 0; applies.length === 0 && tries < 100; tries++) await page.waitForTimeout(50);
  assert.ok(applies.length === 1 && !applies[0]?.includes(`losos.${Name.Giphy} = true;`), applies[0] ?? 'nothing was applied');
  await page.close();
});

const status = async (page: Page, name: Name) => page.locator(`[data-option="${name}"]`).innerText();

await check('a feature that is on and waits for sharing says it is not running, and what starts it', async () => {
  const { page } = await open(false);
  for (const name of [Name.Hive, Name.Mail]) {
    const text = await status(page, name);
    assert.ok(text.includes('Not running'), `${name}: ${text}`);
    assert.ok(text.includes("Share with this network's edge gateways"), `${name}: ${text}`);
  }
  const shots: string | undefined = Bun.env.LOSOS_SHOTS;
  if (shots !== undefined) await page.locator(`[data-option="${Name.Hive}"]`).screenshot({ path: `${shots}/hive-idle.png` });
  await page.close();
});

await check('it says so no longer once the box shares', async () => {
  const { page } = await open(false, false, { reachable: true }, {}, true);
  for (const name of [Name.Hive, Name.Mail]) {
    const text = await status(page, name);
    assert.ok(!text.includes('Not running'), `${name}: ${text}`);
  }
  await page.close();
  // Disk sharing alone starts Hivemind; Mail waits for the mesh as well.
  const disk = await open(false, true);
  assert.ok(!(await status(disk.page, Name.Hive)).includes('Not running'));
  assert.ok((await status(disk.page, Name.Mail)).includes('Not running'));
  await disk.page.close();
});

await browser.close();
await closeServer();
finish();
