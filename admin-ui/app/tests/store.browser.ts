/* The app-store foundation on the Apps pane.
 *
 * The real dist/ bundle, APIs stubbed with page.route(). Checks that the
 * four store sections render alongside Your apps and BoxApps, that the
 * per-system section is administrators-only (non-admin hides it, admin
 * shows both), and that the old flows still work. Every check also fails
 * on a page error or CSP violation.
 *
 * SCREENSHOTS=<dir> also writes the Apps pane screenshot.
 */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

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
  'store-sharing-section',
] as const;

const USER_STORE_SECTIONS = STORE_SECTIONS.filter((id) => id !== 'store-services-section');

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* A signed-in box on the Apps pane; APIs stubbed. */
async function openApps(me: TestMe, shotName?: string): Promise<Page> {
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

  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) => json(route, 200, me));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/apps', (route) => json(route, 200, { available: true, sharedAvailable: false, apps: [] }));
  await page.route('**/api/apps/search**', (route) => json(route, 200, SEARCH));
  await page.route('**/api/user-apps', (route) =>
    json(route, 200, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );

  await page.goto(origin + '/apps', { waitUntil: 'networkidle' });

  if (SHOTS !== null && shotName !== undefined) {
    await page.screenshot({ path: `${SHOTS}/${shotName}.png`, fullPage: true });
  }

  // Page errors surface at check end.
  (page as Page & { __errors?: string[] }).__errors = errors;
  return page;
}

async function clean(page: Page) {
  const errors = (page as Page & { __errors?: string[] }).__errors ?? [];
  const violations = (await page.evaluate(() => window.__violations)) as string[];
  assert.deepEqual(errors, [], 'page errors');
  assert.deepEqual(violations, [], 'CSP violations');
  await page.close();
}

// ── The four sections, alongside Your apps and BoxApps ────────────────────

await check('admin: four store tabs render alongside Your apps and BoxApps', async () => {
  const page = await openApps(ADMIN_ME, 'apps-pane-admin');
  for (const value of ['mcps', 'services', 'skills', 'sharing']) {
    assert.equal(await page.locator(`[data-view="${value}"]`).count(), 1, `${value} tab renders`);
  }
  assert.equal(await page.getByTestId('your-apps').count(), 1, 'Your apps renders');
  assert.ok((await page.getByRole('heading', { name: 'Find more' }).count()) >= 1, 'BoxApps renders');
  await clean(page);
});

await check('admin: system section is marked system scope, user sections user scope', async () => {
  const page = await openApps(ADMIN_ME);
  await page.locator('[data-view="system"]').click();
  assert.equal(await page.getByTestId('store-services-section').getAttribute('data-scope'), 'system');
  await page.locator('[data-view="user"]').click();
  for (const id of USER_STORE_SECTIONS) {
    assert.equal(await page.getByTestId(id).getAttribute('data-scope'), 'user', `${id} scope`);
  }
  await clean(page);
});

// ── Per-system vs per-user scope ───────────────────────────────────────────

await check('non-admin cannot select the system/Docker category in the scope switcher', async () => {
  const page = await openApps(USER_ME);
  assert.equal(await page.getByTestId('store-category-switcher').count(), 1, 'switcher renders');
  assert.equal(await page.locator('[data-view="system"]').count(), 0, 'system scope not offered');
  assert.equal(await page.getByRole('tab', { name: 'System' }).count(), 0, 'system scope not selectable');
  assert.equal(await page.locator('[data-view="user"][aria-selected="true"]').count(), 1, 'user scope selected');
  await clean(page);
});

await check('admin: scope switcher offers System and User', async () => {
  const page = await openApps(ADMIN_ME);
  assert.equal(await page.locator('[data-view="system"]').count(), 1);
  assert.equal(await page.locator('[data-view="user"]').count(), 1);
  await clean(page);
});

await check('non-admin: Docker apps section hidden, user sections still shown', async () => {
  const page = await openApps(USER_ME, 'apps-pane-non-admin');
  assert.equal(await page.getByTestId('store-services-section').count(), 0, 'system section hidden');
  for (const id of USER_STORE_SECTIONS) {
    assert.equal(await page.getByTestId(id).count(), 1, `${id} renders`);
  }
  assert.equal(await page.getByTestId('your-apps').count(), 1, 'Your apps renders');
  assert.ok((await page.getByRole('heading', { name: 'Find more' }).count()) >= 1, 'BoxApps renders');
  await clean(page);
});

await check('admin: both system and user sections shown', async () => {
  const page = await openApps(ADMIN_ME);
  await page.locator('[data-view="system"]').click();
  assert.equal(await page.getByTestId('store-services-section').count(), 1);
  await page.locator('[data-view="user"]').click();
  for (const id of USER_STORE_SECTIONS) assert.equal(await page.getByTestId(id).count(), 1, `${id} renders`);
  await clean(page);
});

// ── Old flows still work ───────────────────────────────────────────────────

await check('old flows: Your apps renders empty, BoxApps search still finds apps', async () => {
  const page = await openApps(ADMIN_ME);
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
