/* Storage › Combined storage (src/screens/settings/mesh-storage.tsx),
 * over the hive plugin's GET /api/hive/storage.
 *
 * What is checked: the section is there by itself once boxes are paired and
 * absent before; it says what the boxes have together, what fits in copies
 * and what each box adds; a box that is off and a volume short of a copy
 * say so; and the next reading replaces the picture without a reload.
 *
 * LOSOS_SHOTS=<dir> saves the section there. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const shots: string | undefined = Bun.env.LOSOS_SHOTS;

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

enum Size {
  Gib = 1024 ** 3,
}

class Fixture {
  static box(name: string, free: number, used: number, on = true) {
    return { name, on, shares: on, pooled: name === 'beta.local', free: free * Size.Gib, used: used * Size.Gib };
  }

  static storage(gammaOn: boolean) {
    const boxes = ['alpha.local', 'beta.local', 'gamma.local'];
    const parts = [Fixture.box('alpha.local', 380, 20), Fixture.box('beta.local', 180, 20)];
    parts.push(gammaOn ? Fixture.box('gamma.local', 80, 20) : Fixture.box('gamma.local', 0, 0, false));
    const current = gammaOn ? boxes : boxes.slice(0, 2);
    const state = gammaOn ? 'ready' : 'degraded';
    const free = parts.reduce((sum, part) => sum + part.free, 0);
    const used = parts.reduce((sum, part) => sum + part.used, 0);
    return {
      on: true, state, thisBox: 'alpha.local', total: free + used, free, used,
      copies: 3, room: (gammaOn ? 80 : 0) * Size.Gib, boxes: parts,
      volumes: [{ name: 'photos', account: 'mesh', size: 20 * Size.Gib, boxes, current, mountedOn: 'beta.local', state }],
    };
  }
}

async function open(answer: () => unknown, admin = true) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 1400 }, locale: 'en-US' });
  const page = await context.newPage();
  await page.clock.install();
  await page.route('**/api/**', (route) => json(route, {}));
  await page.route('**/api/setup/claim', (route) => json(route, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, { name: 'eva', displayName: 'Eva', groups: [admin ? 'losos-admins' : 'losos-storage'], admin, spareKey: false, sections: ['storage'], standalone: true }),
  );
  await page.route('**/api/status', (route) => json(route, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/state', (route) => json(route, { mode: 'mesh', sharing: true }));
  await page.route('**/api/settings', (route) =>
    json(route, { sharingMyStorage: true, hostName: 'alpha', proxyEnable: true, clusterEnable: true, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00' }),
  );
  await page.route('**/api/edge', (route) => json(route, { reachable: false, official: false, edges: [], lanSearched: true, configuredUrl: null, checkedAt: 1 }));
  await page.route('**/api/hive', (route) => json(route, { on: true, standby: true, key: null, peers: [], pool: [] }));
  await page.route('**/api/hive/storage', (route) => json(route, answer()));
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  const asked = admin ? page.waitForResponse('**/api/hive/storage') : Promise.resolve();
  await page.goto(origin + '/storage');
  await page.locator('[data-task=add-disk]').waitFor();
  await asked;
  return { page, context, section: page.getByTestId('mesh-storage') };
}

await check('the boxes\' storage is there by itself, with what fits in copies', async () => {
  const { context, section } = await open(() => Fixture.storage(true));
  await section.waitFor();
  assert.equal(await section.getAttribute('data-mesh-storage'), 'ready');
  assert.equal(await section.getAttribute('data-fold'), 'Combined storage');
  assert.equal(await section.locator('[data-storage=total]').innerText(), '700 GB');
  assert.equal(await section.locator('[data-storage=room]').innerText(), '80 GB, in 3 copies');
  assert.equal(await section.getByRole('img').getAttribute('aria-label'), '700 GB together: 60 GB used, 640 GB free');
  const alpha = await section.locator('[data-box="alpha.local"]').innerText();
  assert.match(alpha, /This box/);
  assert.match(alpha, /400 GB/);
  const volume = section.locator('[data-volume="mesh.photos"]');
  assert.equal(await volume.getAttribute('data-volume-state'), 'ready');
  assert.match(await volume.innerText(), /in use on beta\.local[\s\S]*3 of 3 copies/);
  if (shots) await section.screenshot({ path: `${shots}/mesh-storage.png` });
  await context.close();
});

await check('a box going off shows at the next reading', async () => {
  let gammaOn = true;
  const { page, context, section } = await open(() => Fixture.storage(gammaOn));
  await section.waitFor();
  gammaOn = false;
  await page.clock.runFor(16_000);
  const gamma = section.locator('[data-box="gamma.local"][data-box-on="no"]');
  await gamma.waitFor();
  assert.match(await gamma.innerText(), /Not answering/);
  assert.equal(await section.getAttribute('data-mesh-storage'), 'degraded');
  assert.match(await section.locator('[data-volume="mesh.photos"]').innerText(), /2 of 3 copies/);
  assert.equal(await section.locator('[data-storage=room]').innerText(), 'None right now');
  if (shots) await section.screenshot({ path: `${shots}/mesh-storage-off.png` });
  await context.close();
});

await check('a picture the box no longer confirms says so, until it does', async () => {
  let answers = true;
  const { page, context, section } = await open(() => Fixture.storage(true));
  await section.waitFor();
  await page.route('**/api/hive/storage', (route) => (answers ? json(route, Fixture.storage(true)) : route.abort()));
  assert.equal(await section.getByText('Not up to date').count(), 0);
  answers = false;
  await page.clock.runFor(16_000);
  await section.getByText('Not up to date').waitFor();
  assert.equal(await section.locator('[data-storage=total]').innerText(), '700 GB');
  answers = true;
  await page.clock.runFor(16_000);
  await section.getByText('Not up to date').waitFor({ state: 'detached' });
  await context.close();
});

await check('the figures go when the box no longer lets the person in', async () => {
  let known = true;
  const { page, context, section } = await open(() => Fixture.storage(true));
  await section.waitFor();
  await page.route('**/api/**', (route) => (known ? route.fallback() : route.fulfill({ status: 401, body: '{}' })));
  known = false;
  await page.clock.runFor(16_000);
  await section.waitFor({ state: 'detached' });
  await context.close();
});

await check('two accounts with a volume of one name can be told apart', async () => {
  const storage = Fixture.storage(true);
  const [photos] = storage.volumes;
  const volumes = [photos, { ...photos, account: 'shared' }, { ...photos, name: 'notes' }];
  const { context, section } = await open(() => ({ ...storage, volumes }));
  await section.waitFor();
  assert.match(await section.locator('[data-volume="mesh.photos"]').innerText(), /Account mesh/);
  assert.match(await section.locator('[data-volume="shared.photos"]').innerText(), /Account shared/);
  assert.doesNotMatch(await section.locator('[data-volume="mesh.notes"]').innerText(), /Account/);
  await context.close();
});

await check('a box outside the mesh, or with no paired box, shows no such section', async () => {
  const alone = { ...Fixture.storage(true), boxes: [Fixture.box('alpha.local', 380, 0)], volumes: [] };
  for (const answer of [{ on: false }, alone]) {
    const { page, context, section } = await open(() => answer);
    await page.clock.runFor(16_000);
    assert.equal(await section.count(), 0);
    await context.close();
  }
});

await check('someone who is not an administrator does not get it', async () => {
  let asked = 0;
  const { page, context, section } = await open(() => ((asked += 1), Fixture.storage(true)), false);
  await page.clock.runFor(16_000);
  assert.equal(asked, 0);
  assert.equal(await section.count(), 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
