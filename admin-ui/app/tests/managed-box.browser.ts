/* The admin pages of a box that joined a local edge gateway
 * (src/lib/managed.ts).
 *
 * What is checked: the pages whose options the gateway sets stand under
 * "Managed by the edge" and link to the gateway; their controls are locked,
 * and the box's own way out of the home network is not; Leave on the Mesh
 * page gives everything back; a box that joined none has none of it; and a
 * person who is no administrator keeps their sidebar. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const url = 'http://192.168.1.2:8080';
const sections = ['storage', 'backup', 'apps', 'market', 'network', 'look', 'lab', 'access'];
const settings = {
  sharingMyStorage: false,
  hostName: 'office-box',
  gpuEnable: false,
  proxyEnable: true,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};
const document = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();
const options = { ...document, available: true, stray: [], excluded: {}, options: document.options.map((one: object) => ({ ...one, set: null })) };

/** The options the gateway sets; the others stay the box's own. */
const managed = new Set(document.options.filter((one: { managed?: boolean }) => one.managed === true).map((one: { name: string }) => one.name));

/** What the gateway changed, as lososd wrote it down. */
const changes = [
  { at: 1_790_000_300, gateway: url, by: 'eva', kind: 'option', name: 'hardening.usbguard', value: 'true' },
  { at: 1_790_000_200, gateway: url, by: 'manage-key', kind: 'option', name: 'hostName', value: null },
  { at: 1_790_000_100, gateway: url, by: null, kind: 'call', route: 'POST /api/apps/compose', outcome: 'rejected' },
];

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open(path: string, { joined = true, admin = true }: { joined?: boolean; admin?: boolean } = {}) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  const posts: unknown[] = [];
  let member = joined;
  const edge = () => ({
    reachable: true,
    official: false,
    edges: [{ name: 'Office edge', url, source: 'lan', official: false, onNetwork: true }],
    lanSearched: true,
    configuredUrl: null,
    checkedAt: 1,
    path: { url, source: 'lan' },
    manage: { candidate: { name: 'Office edge', url }, refused: null, managedBy: member ? url : null, active: member },
  });
  await page.route('**/api/**', (route) => json(route, 200, {}));
  for (const absent of ['domains', 'hidden']) await page.route(`**/api/${absent}`, (route) => json(route, 404, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, {
      name: 'eva',
      displayName: 'Eva',
      groups: admin ? ['losos-admins'] : [],
      admin,
      spareKey: false,
      sections,
      standalone: true,
      managedBy: member ? { url, name: 'Office edge' } : null,
    }),
  );
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, settings));
  await page.route('**/api/options', (route) => json(route, 200, options));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/edge', (route) => json(route, 200, edge()));
  await page.route('**/api/edge/changes', (route) => (admin ? json(route, 200, { changes }) : json(route, 403, {})));
  await page.route('**/api/edge/path', (route) => {
    const body = JSON.parse(route.request().postData() ?? '{}');
    posts.push(body);
    member = body.url != null;
    return json(route, 200, edge());
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, context, errors, posts };
}

const strip = (page: Page) => page.getByTestId('managed-strip');
const section = (page: Page) => page.getByRole('navigation').getByRole('button', { name: 'Managed by the edge' });

console.log('admin-ui joined box checks');

await check('the pages the gateway sets stand in one section and link to the gateway', async () => {
  const { page, context, errors } = await open('/settings/security');
  await strip(page).waitFor();
  assert.match(await strip(page).innerText(), /Office edge sets the options on this page/);
  assert.equal(await strip(page).getByRole('link', { name: 'Change on the gateway' }).getAttribute('href'), `${url}/manage/settings`);
  assert.equal(await section(page).getAttribute('aria-expanded'), 'true');
  const nav = page.getByRole('navigation');
  for (const name of ['Mesh', 'Network', 'Security', 'Hardware', 'AI', 'Features', 'Advanced', 'History']) {
    assert.equal(await nav.getByRole('link', { name, exact: true }).count(), 1, `${name} in the sidebar`);
  }
  assert.deepEqual(errors, []);
  await context.close();
});

await check('their controls are locked, all but the options that stay the box\'s own', async () => {
  for (const path of ['/settings/security', '/settings/hardware', '/settings/features', '/settings/ai']) {
    const { page, context } = await open(path);
    await strip(page).waitFor();
    const switches = page.locator('main').getByRole('switch');
    assert.ok((await switches.count()) > 0, `${path} has no switch`);
    for (const one of await switches.all()) {
      const name = await one.evaluate((input) => input.closest('[data-option]')?.getAttribute('data-option') ?? null);
      const own = name !== null && !managed.has(name);
      assert.equal(await one.isDisabled(), !own, `${path}: ${name}`);
    }
    await context.close();
  }
});

await check("the box's own link out of the home network stays open", async () => {
  const { page, context } = await open('/settings/network');
  await strip(page).waitFor();
  assert.equal(await page.getByLabel('Called').first().isDisabled(), true);
  const outside = page.getByRole('switch', { name: /Reachable from outside/ });
  assert.equal(await outside.isDisabled(), false);
  await context.close();
});

await check('the Mesh page lists what the gateway changed, and who did it', async () => {
  const { page, context, errors } = await open('/settings/mesh');
  const list = page.getByTestId('gateway-changes');
  await list.waitFor();
  const text = await list.innerText();
  assert.match(text, /later: true\s+eva, /);
  assert.match(text, /called: default\s+With the manage key, /);
  assert.match(text, /POST \/api\/apps\/compose \(refused\)\s+Administrator not named, /);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('Leave on the Mesh page gives the pages back', async () => {
  const { page, context, posts, errors } = await open('/settings/mesh');
  const row = page.getByTestId('joined-gateway');
  await row.waitFor();
  assert.match(await row.innerText(), /This box joined Office edge/);
  assert.match(await row.innerText(), /Managing/);
  await row.getByRole('button', { name: 'Leave' }).click();
  await page.getByText('This box left Office edge', { exact: true }).first().waitFor();
  assert.deepEqual(posts, [{ url: null }]);
  await row.waitFor({ state: 'detached' });
  await section(page).waitFor({ state: 'detached' });
  assert.equal(await strip(page).count(), 0);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a box that joined no gateway has none of it', async () => {
  const { page, context } = await open('/settings/security', { joined: false });
  await page.locator('main').getByRole('switch').first().waitFor();
  assert.equal(await strip(page).count(), 0);
  assert.equal(await section(page).count(), 0);
  assert.equal(await page.locator('main').getByRole('switch').first().isDisabled(), false);
  await context.close();
});

await check('a person who is no administrator keeps their sidebar', async () => {
  const { page, context } = await open('/', { admin: false });
  await page.getByRole('navigation').first().waitFor();
  assert.equal(await section(page).count(), 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
