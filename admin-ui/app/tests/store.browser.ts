/* The compact Apps store.
 *
 * The real dist/ bundle, APIs stubbed with page.route(). Checks that the
 * shelf talks to /api/store/*, that categories live in the sidebar and one
 * pill row, that system services are administrators-only, and that Your
 * apps and BoxApps still work on the default view. Every check also fails
 * on a page error or CSP violation.
 *
 * SCREENSHOTS=<dir> also writes the Apps pane screenshot.
 */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { stubStoreApi } from './store-stub.ts';

declare global {
  interface Window {
    __violations: string[];
  }
}

const TOKEN = 'a'.repeat(64);
const SHOTS = Bun.env.SCREENSHOTS ?? null;
const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const SETTINGS = {
  sharingMyStorage: false,
  hostName: 'mattbox',
  gpuEnable: false,
  proxyEnable: false,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningApparmor: false,
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};

const JELLYFIN = { repo: 'https://utkuozdemir.org/helm-charts', name: 'jellyfin', version: '2.0.0' };

const SEARCH = {
  sources: ['Artifact Hub'],
  results: [
    {
      id: 'jellyfin',
      name: 'jellyfin',
      version: '2.0.0',
      summary: 'Jellyfin',
      source: 'utkuozdemir',
      homepage: 'https://jellyfin.org',
      chart: JELLYFIN,
    },
  ],
};

interface TestMe {
  name: string;
  displayName: string;
  groups: string[];
  admin: boolean;
  spareKey: boolean;
  sections: string[];
  shared: string[];
}

const ADMIN_ME: TestMe = {
  name: 'matus',
  displayName: 'Matus',
  groups: ['losos-admins'],
  admin: true,
  spareKey: false,
  sections: ['storage', 'apps'],
  shared: [],
};

const USER_ME: TestMe = {
  name: 'guest',
  displayName: 'Guest',
  groups: [],
  admin: false,
  spareKey: false,
  sections: ['apps'],
  shared: [],
};

const STORE_SECTIONS = [
  'store-mcps-section',
  'store-services-section',
  'store-skills-section',
  'store-sharing-teaser',
] as const;

const USER_STORE_SECTIONS = STORE_SECTIONS.filter((id) => id !== 'store-services-section');

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Opened {
  page: Page;
  hits: string[];
}

/* A signed-in box on the Apps pane; APIs stubbed. */
async function openApps(
  me: TestMe,
  shotName?: string,
  path = '/apps',
  rail = false,
): Promise<Opened> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  });
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), TOKEN);
  if (rail) {
    await page.addInitScript(() => window.localStorage.setItem('losos-sidebar', 'collapsed'));
  }

  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/health', (route) => json(route, 200, { ok: true }));
  await page.route('**/api/me', (route) => json(route, 200, me));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/apps', (route) => json(route, 200, { available: true, sharedAvailable: false, apps: [] }));
  await page.route('**/api/apps/search**', (route) => json(route, 200, SEARCH));
  await page.route('**/api/user-apps', (route) =>
    json(route, 200, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );
  const stub = await stubStoreApi(page);

  await page.goto(origin + path, { waitUntil: 'networkidle' });
  await page.getByTestId('store-shelf').waitFor();

  if (SHOTS !== null && shotName !== undefined) {
    await page.screenshot({ path: `${SHOTS}/${shotName}.png`, fullPage: true });
  }

  (page as Page & { __errors?: string[] }).__errors = errors;
  return { page, hits: stub.hits };
}

async function clean(page: Page) {
  const errors = (page as Page & { __errors?: string[] }).__errors ?? [];
  const violations = (await page.evaluate(() => window.__violations)) as string[];
  assert.deepEqual(errors, [], 'page errors');
  assert.deepEqual(violations, [], 'CSP violations');
  await page.close();
}

function hit(hits: string[], method: string, path: string): boolean {
  return hits.some((entry) => entry === `${method} ${path}`);
}

// ── Compact shelf, backed by /api/store/* ─────────────────────────────────

await check('admin: compact shelf loads catalogues from /api/store', async () => {
  const { page, hits } = await openApps(ADMIN_ME, 'apps-pane-admin');
  assert.equal(await page.getByTestId('store-shelf').count(), 1, 'shelf renders');
  assert.equal(await page.getByTestId('store-search').count(), 1, 'one search field');
  assert.equal(await page.getByTestId('store-pills').count(), 1, 'one pill row');
  assert.equal(await page.getByTestId('store-category-switcher').count(), 0, 'old stacked switcher gone');
  for (const id of STORE_SECTIONS) {
    assert.equal(await page.getByTestId(id).count(), 1, `${id} renders`);
  }
  assert.ok(hit(hits, 'GET', '/api/store/mcps'), 'GET /api/store/mcps');
  assert.ok(hit(hits, 'GET', '/api/store/services'), 'GET /api/store/services');
  assert.ok(hit(hits, 'GET', '/api/store/skills'), 'GET /api/store/skills');
  assert.ok(hit(hits, 'GET', '/api/store/installed'), 'GET /api/store/installed');
  assert.equal(await page.getByTestId('your-apps').count(), 1, 'Your apps renders');
  assert.ok((await page.getByRole('heading', { name: 'Find more' }).count()) >= 1, 'BoxApps renders');
  await clean(page);
});

await check('admin: system section is marked system scope, user sections user scope', async () => {
  const { page } = await openApps(ADMIN_ME);
  assert.equal(await page.getByTestId('store-services-section').getAttribute('data-scope'), 'system');
  for (const id of USER_STORE_SECTIONS) {
    if (id === 'store-sharing-teaser') {
      assert.equal(await page.getByTestId(id).getAttribute('data-scope'), 'user', `${id} scope`);
      continue;
    }
    assert.equal(await page.getByTestId(id).getAttribute('data-scope'), 'user', `${id} scope`);
  }
  await clean(page);
});

await check('categories live in the sidebar under Apps', async () => {
  const { page } = await openApps(ADMIN_ME);
  const mcp = page.locator('a[href="/apps?view=mcp"]');
  assert.ok((await mcp.count()) >= 1, 'MCP sidebar entry');
  await mcp.first().click();
  await page.waitForURL(/view=mcp/);
  await page.locator('[data-store-view="mcp"]').waitFor();
  assert.equal(await page.getByTestId('store-shelf').getAttribute('data-store-view'), 'mcp', 'shelf is the MCP view');
  assert.equal(await page.getByTestId('store-mcps-section').count(), 1, 'MCP view');
  assert.equal(await page.getByTestId('store-services-section').count(), 0, 'services hidden on MCP view');
  assert.equal(await page.getByTestId('your-apps').count(), 0, 'Your apps stays on All');
  await clean(page);
});

await check('one pill row filters views, with More for overflow', async () => {
  const { page } = await openApps(ADMIN_ME);
  const pills = page.getByTestId('store-pills');
  assert.equal(await pills.getAttribute('role'), 'radiogroup');
  assert.equal(await pills.locator('[data-view="all"][aria-checked="true"]').count(), 1, 'All selected');
  assert.equal(await pills.locator('[data-view="mcp"]').count(), 1, 'MCP pill');
  assert.equal(await page.getByTestId('store-pills-more').count(), 1, 'More overflow');

  await pills.locator('[data-view="mcp"]').click();
  await page.waitForURL(/view=mcp/);
  assert.equal(await page.getByTestId('store-mcps-section').count(), 1);
  await clean(page);
});

await check('non-admin cannot select system-service categories', async () => {
  const { page, hits } = await openApps(USER_ME, 'apps-pane-non-admin');
  assert.equal(await page.getByTestId('store-category-switcher').count(), 0, 'old switcher gone');
  assert.equal(await page.locator('[data-view="services"]').count(), 0, 'system services not offered');
  assert.equal(await page.locator('[data-view="automation"]').count(), 0, 'automation hidden');
  assert.equal(await page.getByTestId('store-services-section').count(), 0, 'system section hidden');
  assert.ok(!hit(hits, 'GET', '/api/store/services'), 'non-admin does not call services');
  for (const id of USER_STORE_SECTIONS) {
    assert.equal(await page.getByTestId(id).count(), 1, `${id} renders`);
  }
  await clean(page);
});

await check('admin: both system and user sections shown', async () => {
  const { page } = await openApps(ADMIN_ME);
  assert.equal(await page.getByTestId('store-services-section').count(), 1);
  for (const id of USER_STORE_SECTIONS) assert.equal(await page.getByTestId(id).count(), 1, `${id} renders`);
  await clean(page);
});

await check('compact rail: Apps categories open in a flyout beside the icon', async () => {
  const { page } = await openApps(ADMIN_ME, 'apps-pane-rail', '/apps', true);
  const trigger = page.getByTestId('sidebar-flyout-apps');
  await trigger.waitFor();
  assert.equal(await trigger.getAttribute('aria-label'), 'Store', 'icon is named');
  await trigger.hover();
  const menu = page.getByTestId('sidebar-flyout-apps-menu');
  await menu.waitFor();
  assert.ok((await menu.innerText()).includes('MCP / assistants'), 'MCP in flyout');
  await menu.locator('[data-view="mcp"]').click();
  await page.waitForURL(/view=mcp/);
  assert.equal(await page.getByTestId('store-mcps-section').count(), 1, 'MCP view from rail flyout');
  await clean(page);
});

await check('compact rail: Mesh, Settings and Cloud each open a flyout of their own', async () => {
  const { page } = await openApps({ ...ADMIN_ME, shared: ['cloud'] }, undefined, '/apps', true);
  const mesh = page.getByTestId('sidebar-flyout-mesh');
  await mesh.waitFor();
  assert.equal(await mesh.getAttribute('aria-label'), 'Mesh', 'Mesh icon is named');
  await mesh.hover();
  const meshMenu = page.getByTestId('sidebar-flyout-mesh-menu');
  await meshMenu.waitFor();
  assert.ok((await meshMenu.innerText()).includes('Market'), 'Market in Mesh flyout');
  assert.equal(await meshMenu.locator('[data-href="/machines"]').count(), 1, 'Machines in Mesh flyout');
  assert.equal(await meshMenu.locator('[data-href="/settings/market"]').count(), 1, 'Market destination');

  const settings = page.getByTestId('sidebar-flyout-settings');
  await settings.hover();
  const settingsMenu = page.getByTestId('sidebar-flyout-settings-menu');
  await settingsMenu.waitFor();
  assert.equal(await meshMenu.count(), 0, 'Mesh flyout closed when Settings opened');
  assert.ok((await settingsMenu.innerText()).includes('Network'), 'Network in Settings flyout');
  assert.equal(await settingsMenu.locator('[data-href="/settings/network"]').count(), 1, 'Network destination');

  const cloud = page.getByTestId('sidebar-flyout-cloud');
  await cloud.waitFor();
  assert.equal(await cloud.getAttribute('aria-label'), 'Cloud', 'Cloud icon is named');
  await cloud.hover();
  const cloudMenu = page.getByTestId('sidebar-flyout-cloud-menu');
  await cloudMenu.waitFor();
  assert.ok((await cloudMenu.innerText()).includes('Photos'), 'Photos in Cloud flyout');
  assert.equal(await cloudMenu.locator('[data-href="/cloud/photos"]').count(), 1, 'Photos is a Cloud destination');
  await clean(page);
});

await check('compact rail: the notification bell sits directly above the account button', async () => {
  const { page } = await openApps(ADMIN_ME, undefined, '/apps', true);
  const bell = page.getByTestId('notification-bell');
  const person = page.getByTestId('signed-in-as');
  await bell.waitFor();
  await person.waitFor();
  const bellBox = await bell.boundingBox();
  const personBox = await person.boundingBox();
  assert.ok(bellBox !== null && personBox !== null, 'footer controls missing');
  assert.ok(bellBox.y + bellBox.height <= personBox.y + 2, 'bell is not above the account button');
  assert.ok(Math.abs(bellBox.x - personBox.x) <= 8, 'bell is not stacked on the account button');
  await clean(page);
});

await check('compact rail: section icons share one vertical column', async () => {
  const { page } = await openApps({ ...ADMIN_ME, shared: ['cloud'] }, undefined, '/apps', true);
  const buttons = page.locator('[data-slot="sidebar-content"] [data-slot="sidebar-menu-button"]');
  const n = await buttons.count();
  assert.ok(n >= 4, `too few rail buttons: ${n}`);
  const xs: number[] = [];
  for (let i = 0; i < n; i++) {
    const box = await buttons.nth(i).boundingBox();
    if (box !== null) xs.push(Math.round(box.x));
  }
  const spread = Math.max(...xs) - Math.min(...xs);
  assert.ok(spread <= 2, `rail icons zigzag by ${spread}px: ${xs.join(',')}`);
  await clean(page);
});

await check('non-admin cannot remove an installed service', async () => {
  const { page } = await openApps(USER_ME, 'apps-store-installed-user', '/apps?view=installed');
  await page.getByTestId('store-installed-list').waitFor();
  const service = page.locator('[data-kind="service"]');
  assert.ok((await service.count()) >= 1, 'a service is listed');
  assert.equal(await service.getByTestId('store-service-remove').count(), 0, 'no service remove');
  assert.equal(await service.getByTestId('store-mcps-remove').count(), 0, 'no mcp remove on a service');
  const mcp = page.locator('[data-kind="mcp"]');
  assert.ok((await mcp.count()) >= 1, 'an MCP is listed');
  assert.equal(await mcp.getByTestId('store-mcps-remove').count(), 1, 'MCP remove stays');
  await clean(page);
});

await check('old flows: Your apps renders empty, BoxApps search still finds apps', async () => {
  const { page } = await openApps(ADMIN_ME);
  assert.equal(await page.getByTestId('your-apps').count(), 1);
  assert.equal(await page.getByTestId('your-apps-make').count(), 1, 'Make an app button');
  const search = page.getByPlaceholder('Search for an app');
  await search.fill('jellyfin');
  await page.locator('[data-slot="table"] tbody tr').first().waitFor();
  assert.ok((await page.getByRole('button', { name: 'Install jellyfin' }).count()) >= 1, 'install offered');
  await clean(page);
});

await browser.close();
await closeServer();
finish();
