/* Joining from the Mesh page (src/screens/settings/gateway-row.tsx and
 * needs-name-row.tsx): a gateway the box only found has Connect on its row,
 * a joined one does not, and a switch held back by the box's stock name says
 * so on the page with the way to rename it.
 *
 * LOSOS_SHOTS=<dir> also saves one picture per state there. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const shots: string | undefined = Bun.env.LOSOS_SHOTS;

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const gateway = 'http://losos-edge.local:8443';
const gatewayName = 'losos edge on losos-edge';
const settings = {
  sharingMyStorage: false, sharingLocally: false, hostName: 'losos', gpuEnable: false, proxyEnable: true,
  clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00',
  hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false,
};
const edgeDoc = (managedBy: string | null, joining: string | null = null) => ({
  reachable: true, official: false, lanSearched: true, configuredUrl: null, checkedAt: 1760000000,
  discovery: { state: 'found', lastLookedAt: 1760000000 }, preferredUrl: managedBy,
  path: { name: gatewayName, url: gateway, source: 'lan', tunnel: 'losos-edge.local:2333', tier: 'secondary' },
  edges: [{ name: gatewayName, url: gateway, source: 'lan', official: false, tier: 'secondary', onNetwork: true, latencyMs: 4, version: '1.0.0' }],
  manage: { managedBy, active: managedBy !== null, joining: joining === null ? null : { url: gateway, state: joining } },
});

interface Box {
  hostName?: string;
  admin?: boolean;
  joined?: boolean;
  /** What the box waits for on its way into the gateway. */
  joining?: string;
  /** The gateway takes the box after this many looks. */
  takenAfter?: number;
  width?: number;
}

async function open({ hostName = 'losos', admin = true, joined = false, joining, takenAfter = Infinity, width = 1280 }: Box = {}) {
  const context = await browser.newContext({ viewport: { width, height: 1000 }, colorScheme: 'dark' });
  const page = await context.newPage();
  const posts: unknown[] = [];
  let looks = 0;
  const taken = () => joined || looks > takenAfter;
  await page.addInitScript(() => sessionStorage.setItem('losos-admin-token', 'a'.repeat(64)));
  await page.route('**/api/**', (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path === '/api/me') {
      return json(route, 200, { name: 'ada', displayName: 'Ada', groups: [], admin, spareKey: false, sections: ['storage', 'network'], managedBy: taken() ? { url: gateway, name: gatewayName } : null });
    }
    if (path === '/api/settings') return json(route, 200, { ...settings, hostName });
    if (path === '/api/edge') {
      looks += 1;
      return json(route, 200, taken() ? edgeDoc(gateway) : edgeDoc(null, joining));
    }
    if (path === '/api/edge/path') {
      posts.push(route.request().postDataJSON());
      return json(route, 200, { cluster: null, path: edgeDoc(gateway).path, preferredUrl: gateway });
    }
    if (path === '/api/state') return json(route, 200, { storageMode: 'local', sharingMyStorage: false, recoveryCodeStored: true });
    if (path === '/api/status') return json(route, 200, { job: null, status: 'idle', message: '' });
    return json(route, 404, { error: 'not served' });
  });
  await page.goto(`${origin}/mesh`);
  await page.locator(`[data-edge-url="${gateway}"]`).waitFor({ state: 'attached' });
  return { page, posts, close: () => context.close() };
}

async function shot(page: Awaited<ReturnType<typeof open>>['page'], name: string) {
  if (shots !== undefined) await page.screenshot({ path: `${shots}/${name}.png` });
}

await check('a gateway in use but not joined has Connect on its row, which says what joining does first', async () => {
  const { page, posts, close } = await open();
  await shot(page, 'mesh');
  await page.locator(`[data-edge-url="${gateway}"]`).getByRole('button', { name: 'Connect', exact: true }).click();
  const detail = page.locator(`[data-edge-detail="${gateway}"]`);
  await detail.waitFor();
  assert.match(await detail.innerText(), /This gateway sets this box's options/);
  assert.deepEqual(posts, [], 'the row joined without saying what it does');
  await detail.getByRole('button', { name: 'Connect', exact: true }).click();
  await page.locator('[data-toast]').filter({ hasText: /Connecting to/ }).waitFor({ timeout: 5000 });
  assert.deepEqual(posts, [{ url: gateway }]);
  await close();
});

await check('no Connect on the row once the box joined, or for someone who is no administrator', async () => {
  for (const box of [{ joined: true }, { admin: false }]) {
    const { page, close } = await open(box);
    assert.equal(await page.locator('[data-edge-connect]').count(), 0, JSON.stringify(box));
    await close();
  }
});

await check('a box the gateway has not taken says what it waits for, keeps its settings and can cancel', async () => {
  const words: Record<string, RegExp> = {
    waiting: /Waiting for the gateway/, silent: /does not answer/, nameTaken: /has the same name/,
    refused: /refused this box/, managesNone: /manages no boxes/,
  };
  for (const [joining, word] of Object.entries(words)) {
    const { page, posts, close } = await open({ hostName: 'kitchen', joining });
    const row = page.locator(`[data-joining="${joining}"]`);
    assert.match(await row.innerText(), word);
    assert.equal(await page.locator('[data-edge-connect]').count(), 0, joining);
    assert.equal(await page.getByRole('switch', { name: 'Join the mesh', exact: true }).isDisabled(), false, joining);
    await shot(page, `mesh-${joining}`);
    await row.getByRole('button', { name: 'Cancel' }).click();
    await page.waitForTimeout(100);
    assert.deepEqual(posts, [{ url: null }], joining);
    await close();
  }
});

await check('the page follows once the gateway takes the box, with no reload', async () => {
  const { page, close } = await open({ hostName: 'kitchen', joining: 'waiting', takenAfter: 1 });
  await page.getByText(`Connected to ${gatewayName}`).waitFor({ timeout: 20000 });
  assert.equal(await page.locator('[data-joining]').count(), 0);
  await shot(page, 'mesh-joined');
  await close();
});

await check('a stock name says on the page what both switches wait for, and links to Network', async () => {
  const { page, close } = await open();
  const needs = page.locator('[data-needs="name"]');
  assert.equal(await needs.count(), 2);
  assert.match(await needs.first().innerText(), /needs a name of its own first/);
  for (const name of ["Share with this network's edge gateways", 'Join the mesh']) {
    assert.equal(await page.getByRole('switch', { name, exact: true }).isDisabled(), true, name);
  }
  await needs.first().getByRole('link', { name: 'Rename' }).click();
  await page.waitForURL('**/settings/network');
  await close();
});

await check('a joined box with a stock name is renamed on the gateway', async () => {
  const { page, close } = await open({ joined: true });
  const link = page.locator('[data-needs="name"]').first().getByRole('link');
  assert.equal(await link.getAttribute('href'), `${gateway}/manage/settings#hostName`);
  await close();
});

await check('a box with a name of its own has both switches and no such row', async () => {
  const { page, close } = await open({ hostName: 'kitchen' });
  assert.equal(await page.locator('[data-needs="name"]').count(), 0);
  assert.equal(await page.getByRole('switch', { name: 'Join the mesh', exact: true }).isDisabled(), false);
  await close();
});

await check('the row fits a phone', async () => {
  const { page, close } = await open({ width: 390 });
  await shot(page, 'mesh-phone');
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.equal(overflow, 0);
  await close();
});

await browser.close();
closeServer();
finish();
