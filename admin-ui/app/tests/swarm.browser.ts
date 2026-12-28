/* Settings › Mesh › Docker Swarm (src/screens/settings/swarm-section.tsx
 * and its api), over backend/src/http/routes_swarm.rs's four routes: start,
 * join (with a refusal), leave, an unavailable daemon, and a joined edgeless
 * box showing no mesh notice. Same arrangement as hive.browser.ts. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Swarm {
  available: boolean;
  state: string;
  cluster: string | null;
  advertiseAddr: string | null;
  managers: string[];
  workerToken: string | null;
  managerToken: string | null;
  nodes: { id: string; hostname: string; role: string; status: string; availability: string; addr: string }[];
}

class Fixture {
  static alone(): Swarm {
    return { available: true, state: 'alone', cluster: null, advertiseAddr: '192.168.1.10', managers: [], workerToken: null, managerToken: null, nodes: [] };
  }

  static manager(): Swarm {
    const node = { id: 'n1', hostname: 'kitchen', role: 'manager', status: 'ready', availability: 'active', addr: '192.168.1.10' };
    return {
      available: true, state: 'manager', cluster: 'abc123', advertiseAddr: '192.168.1.10',
      managers: ['192.168.1.10:2377'], workerToken: 'SWMTKN-worker', managerToken: 'SWMTKN-manager', nodes: [node],
    };
  }

  static worker(): Swarm {
    return { available: true, state: 'worker', cluster: 'abc123', advertiseAddr: null, managers: [], workerToken: null, managerToken: null, nodes: [] };
  }

  static locked(): Swarm {
    return { ...Fixture.worker(), state: 'locked', cluster: null };
  }

  static down(): Swarm {
    return { available: false, state: 'unavailable', cluster: null, advertiseAddr: null, managers: [], workerToken: null, managerToken: null, nodes: [] };
  }

  static settings(edgeless = false) {
    return {
      sharingMyStorage: !edgeless, hostName: 'kitchen', proxyEnable: !edgeless, clusterEnable: edgeless,
      shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00',
    };
  }

  static edge(edgeless = false) {
    return { reachable: !edgeless, official: false, edges: [], lanSearched: true, configuredUrl: null, checkedAt: 1, edgeless };
  }
}

async function open(
  swarm: Swarm,
  { path = '/settings/mesh', edgeless = false }: { path?: string; edgeless?: boolean } = {},
) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 1400 }, locale: 'en-US' });
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin });
  const page = await context.newPage();
  let view = swarm;
  const calls: { path: string; body: unknown }[] = [];
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: true }),
  );
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'mesh', sharing: true }));
  await page.route('**/api/settings', (route) => json(route, 200, Fixture.settings(edgeless)));
  await page.route('**/api/edge', (route) => json(route, 200, Fixture.edge(edgeless)));
  await page.route('**/api/swarm', (route) => json(route, 200, view));
  await page.route('**/api/swarm/init', (route) => {
    calls.push({ path: '/api/swarm/init', body: route.request().postDataJSON() });
    view = Fixture.manager();
    return json(route, 200, view);
  });
  await page.route('**/api/swarm/join', (route) => {
    const body = route.request().postDataJSON() as { manager: string; token: string };
    calls.push({ path: '/api/swarm/join', body });
    if (body.token !== 'SWMTKN-worker') return json(route, 409, { error: 'not a Swarm token' });
    view = Fixture.worker();
    return json(route, 200, view);
  });
  await page.route('**/api/swarm/leave', (route) => {
    calls.push({ path: '/api/swarm/leave', body: route.request().postDataJSON() });
    view = Fixture.alone();
    return json(route, 200, view);
  });
  await page.addInitScript(() => {
    window.localStorage.setItem('losos-tour', 'seen');
    window.localStorage.setItem('losos-settings-folds', 'open');
  });
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  const section = page.getByTestId('mesh-swarm');
  if (path === '/settings/mesh') await section.waitFor();
  return { page, context, section, calls };
}

await check('an admin starts a Swarm, sees tokens and nodes, and copies a token', async () => {
  const { page, context, section, calls } = await open(Fixture.alone());
  await section.locator('[data-testid="swarm-status"][data-state="alone"]').waitFor();
  await section.getByRole('button', { name: 'Start a Swarm', exact: true }).click();
  await section.locator('[data-testid="swarm-status"][data-state="manager"]').waitFor();
  assert.deepEqual(calls, [{ path: '/api/swarm/init', body: {} }]);
  assert.match(await section.innerText(), /Cluster ID[\s\S]*abc123/);
  assert.equal(await section.getByTestId('swarm-node').count(), 1);
  assert.match(await section.getByTestId('swarm-node').innerText(), /kitchen/);
  assert.match(await section.innerText(), /SWMTKN-worker/);
  await section.getByRole('button', { name: 'Copy worker token', exact: true }).click();
  await page.locator('[data-toast]').filter({ hasText: 'Copied' }).waitFor();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), 'SWMTKN-worker');
  await context.close();
});

await check('joining sends the manager and token, keeps them on refusal, and joins on a good token', async () => {
  const { page, context, section, calls } = await open(Fixture.alone());
  await section.getByRole('button', { name: 'Join a Swarm', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await dialog.waitFor();
  const submit = dialog.getByRole('button', { name: 'Join', exact: true });
  assert.equal(await submit.isDisabled(), true);
  await dialog.getByLabel('Manager address').fill('192.168.1.10:2377');
  await dialog.getByLabel('Join token').fill('bad-token');
  await submit.click();
  await page.locator('[data-toast]').filter({ hasText: 'not a Swarm token' }).waitFor();
  assert.equal(await dialog.getByLabel('Manager address').inputValue(), '192.168.1.10:2377');
  assert.equal(await dialog.getByLabel('Join token').inputValue(), 'bad-token');
  assert.deepEqual(calls.at(-1), { path: '/api/swarm/join', body: { manager: '192.168.1.10:2377', token: 'bad-token' } });
  await dialog.getByLabel('Join token').fill('SWMTKN-worker');
  await submit.click();
  await section.locator('[data-testid="swarm-status"][data-state="worker"]').waitFor();
  await dialog.waitFor({ state: 'hidden' });
  assert.deepEqual(calls.at(-1), { path: '/api/swarm/join', body: { manager: '192.168.1.10:2377', token: 'SWMTKN-worker' } });
  assert.equal(await section.getByTestId('swarm-token').count(), 0, 'a worker showed manager tokens');
  await context.close();
});

await check('leaving a Swarm returns the box to alone, and an unavailable daemon says so', async () => {
  const worker = await open(Fixture.worker());
  await worker.section.locator('[data-testid="swarm-status"][data-state="worker"]').waitFor();
  await worker.section.getByRole('button', { name: 'Leave Swarm', exact: true }).click();
  await worker.section.locator('[data-testid="swarm-status"][data-state="alone"]').waitFor();
  assert.deepEqual(worker.calls, [{ path: '/api/swarm/leave', body: null }]);
  await worker.context.close();

  const down = await open(Fixture.down());
  const row = down.section.getByTestId('swarm-status');
  await row.waitFor();
  assert.equal(await row.getAttribute('data-state'), 'unavailable');
  assert.match(await row.innerText(), /Docker daemon is not answering/);
  assert.equal(await down.section.getByRole('button', { name: 'Start a Swarm' }).count(), 0);
  await down.context.close();
});

await check('a Swarm that stays locked can be left', async () => {
  const { context, section, calls } = await open(Fixture.locked());
  const row = section.locator('[data-testid="swarm-status"][data-state="locked"]');
  await row.waitFor();
  assert.match(await row.innerText(), /Locked/);
  await row.getByRole('button', { name: 'Leave Swarm', exact: true }).click();
  await section.locator('[data-testid="swarm-status"][data-state="alone"]').waitFor();
  assert.deepEqual(calls, [{ path: '/api/swarm/leave', body: null }]);
  await context.close();
});

await check('a joined edgeless box shows no mesh notice', async () => {
  const edgeless = await open(Fixture.alone(), { path: '/', edgeless: true });
  await edgeless.page.waitForLoadState('networkidle');
  assert.equal(await edgeless.page.locator('[data-notice="mesh"]').count(), 0);
  await edgeless.context.close();
});

await browser.close();
await closeServer();
finish();
