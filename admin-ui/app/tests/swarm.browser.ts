/* Settings › Mesh, the switch under This network that runs hivemind and the
 * Docker Swarm (src/screens/settings/local-share.tsx) and what the Docker
 * Swarm section shows of it: nothing to press, one shape per state, and a
 * question before the switch turns off. Arranged as hive.browser.ts. */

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

interface Box {
  edgeless?: boolean;
  local?: boolean;
  hostName?: string;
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
    return { available: true, state: 'worker', cluster: '', advertiseAddr: null, managers: [], workerToken: null, managerToken: null, nodes: [] };
  }

  static locked(): Swarm {
    return { ...Fixture.worker(), state: 'locked', cluster: null };
  }

  static down(): Swarm {
    return { available: false, state: 'unavailable', cluster: null, advertiseAddr: null, managers: [], workerToken: null, managerToken: null, nodes: [] };
  }

  static settings({ edgeless = false, local = false, hostName = 'kitchen' }: Box) {
    return {
      sharingMyStorage: !edgeless && !local, sharingLocally: local, hostName, proxyEnable: false, clusterEnable: edgeless && !local,
      shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00',
    };
  }

  /** Three copies of `photos`, all up to date, and one of two of `notes`. */
  static storage() {
    const volume = (name: string, boxes: string[]) => ({
      name, account: 'kindashared', size: 1, boxes, current: boxes, mountedOn: null, state: 'ready',
    });
    return {
      on: true, state: 'ready', thisBox: 'kitchen', total: 1, free: 1, used: 0, copies: 3, room: 1, boxes: [],
      volumes: [volume('photos', ['kitchen', 'attic', 'garage']), volume('notes', ['kitchen', 'attic']), volume('film', ['attic'])],
    };
  }

  static edge(edgeless = false) {
    return { reachable: !edgeless, official: false, edges: [], lanSearched: true, configuredUrl: null, checkedAt: 1, edgeless };
  }
}

async function open(swarm: Swarm, { path = '/settings/mesh', ...box }: Box & { path?: string } = {}) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 1400 }, locale: 'en-US' });
  const page = await context.newPage();
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: true }),
  );
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'mesh', sharing: true }));
  await page.route('**/api/settings', (route) => json(route, 200, Fixture.settings(box)));
  await page.route('**/api/edge', (route) => json(route, 200, Fixture.edge(box.edgeless)));
  await page.route('**/api/swarm', (route) => json(route, 200, swarm));
  await page.route('**/api/hive/storage', (route) => json(route, 200, Fixture.storage()));
  await page.addInitScript(() => {
    window.localStorage.setItem('losos-tour', 'seen');
    window.localStorage.setItem('losos-settings-folds', 'open');
  });
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  const section = page.getByTestId('mesh-swarm');
  if (path === '/settings/mesh') await section.waitFor();
  const share = page.getByRole('switch', { name: "Share with this network's edge gateways" });
  /* The input is visually hidden; the track around it takes the click. */
  const flip = () => page.locator('[data-slot="switch"]').filter({ has: share }).click();
  return { page, context, section, share, flip };
}

await check('a manager shows its nodes, and nothing to press or copy', async () => {
  const { context, section } = await open(Fixture.manager());
  await section.locator('[data-testid="swarm-status"][data-state="manager"]').waitFor();
  assert.match(await section.innerText(), /Cluster ID[\s\S]*abc123/);
  assert.equal(await section.getByTestId('swarm-node').count(), 1);
  assert.match(await section.getByTestId('swarm-node').innerText(), /kitchen/);
  assert.doesNotMatch(await section.innerText(), /SWMTKN/);
  assert.equal(await section.getByRole('button', { name: /start|join|leave|copy|token/i }).count(), 0);
  await context.close();
});

await check('a worker, a box in no Swarm, a locked one and a silent daemon say so', async () => {
  const views: [Swarm, string, RegExp, boolean?][] = [
    [Fixture.worker(), 'worker', /Worker/],
    [Fixture.alone(), 'alone', /Not in a Swarm/],
    [Fixture.locked(), 'locked', /Locked/],
    [Fixture.down(), 'unavailable', /Docker daemon is not answering/, true],
    // With nothing shared its Docker is off, which is no fault.
    [Fixture.down(), 'alone', /Not in a Swarm/],
  ];
  for (const [swarm, state, text, local] of views) {
    const { context, section } = await open(swarm, { local });
    const row = section.locator(`[data-testid="swarm-status"][data-state="${state}"]`);
    await row.waitFor();
    assert.match(await row.innerText(), text);
    // Docker tells no worker its Swarm's id, so there is no row for it.
    assert.equal(await section.getByTestId('swarm-cluster').count(), 0);
    assert.equal(await section.getByRole('button', { name: /start|join|leave|copy|token/i }).count(), 0);
    await context.close();
  }
});

await check('the switch turns on with no edge gateway in reach, and on an edgeless box', async () => {
  for (const edgeless of [false, true]) {
    const { context, share, flip } = await open(Fixture.alone(), { edgeless });
    assert.equal(await share.isEnabled(), true);
    await flip();
    assert.equal(await share.isChecked(), true);
    await context.close();
  }
});

await check('a box with a stock name is asked for a name of its own first', async () => {
  const { page, context, share } = await open(Fixture.alone(), { hostName: 'losos' });
  assert.equal(await share.isDisabled(), true);
  assert.match(await page.locator('[data-section="local-share"]').innerText(), /Give this box a name of its own/);
  await context.close();
});

await check('turning it off says what stops here, and keeping it changes nothing', async () => {
  const { page, context, share, flip } = await open(Fixture.manager(), { local: true });
  await flip();
  const dialog = page.getByRole('dialog');
  await dialog.waitFor();
  assert.equal(await dialog.getByTestId('local-share-off-swarm').getAttribute('data-alone'), 'true');
  const volumes = dialog.getByTestId('local-share-off-volume');
  await volumes.first().waitFor();
  assert.equal(await volumes.count(), 2, 'a volume with no copy here was listed');
  const said = await volumes.evaluateAll((rows) => rows.map((row) => row.getAttribute('data-goes-on')));
  assert.deepEqual(said, ['true', 'false']);
  await dialog.getByRole('button', { name: 'Keep sharing' }).click();
  await dialog.waitFor({ state: 'hidden' });
  assert.equal(await share.isChecked(), true);
  await flip();
  await dialog.getByRole('button', { name: 'Stop sharing' }).click();
  assert.equal(await share.isChecked(), false);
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
