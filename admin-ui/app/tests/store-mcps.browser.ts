/* Store: MCPs on the compact Apps shelf (user scope).
 *
 * The real dist/ bundle, APIs stubbed with page.route() including
 * /api/store/*. Checks catalogue rendering, search, the install dialog
 * with its assistant picker, and removal through DELETE /api/store/installed.
 */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes, type ShellMe } from './harness.ts';
import { stubStoreApi, type StoreStub } from './store-stub.ts';

declare global {
  interface Window {
    __violations: string[];
  }
}

const TOKEN = 'a'.repeat(64);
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

const ME: ShellMe = {
  name: 'matus',
  displayName: 'Matus',
  groups: ['losos-admins'],
  admin: false,
  spareKey: false,
  sections: ['apps'],
  shared: [],
};
const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Opened {
  page: Page;
  stub: StoreStub;
}

async function openApps(tag?: unknown): Promise<Opened> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.localStorage.setItem('losos-tour:matus', 'seen'); // the member tour, already taken
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  });
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), TOKEN);

  await shellRoutes(page, ME);
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/apps', (route) => json(route, 200, { available: true, apps: [] }));
  await page.route('**/api/user-apps', (route) =>
    json(route, 200, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );
  if (tag !== undefined) {
    await page.route('**/api/tag', (route) => json(route, 200, tag));
  }
  const stub = await stubStoreApi(page);

  await page.goto(origin + '/apps', { waitUntil: 'networkidle' });

  (page as Page & { __errors?: string[] }).__errors = errors;
  return { page, stub };
}

async function clean(page: Page) {
  const errors = (page as Page & { __errors?: string[] }).__errors ?? [];
  const violations = (await page.evaluate(() => window.__violations)) as string[];
  assert.deepEqual(errors, [], 'page errors');
  assert.deepEqual(violations, [], 'CSP violations');
  await page.close();
}

const section = (page: Page) => page.getByTestId('store-mcps-section');

await check('catalogue renders from GET /api/store/mcps', async () => {
  const { page, stub } = await openApps();
  const s = section(page);
  assert.equal(await s.count(), 1, 'section renders');
  assert.equal(await s.getAttribute('data-scope'), 'user', 'user scope');
  assert.ok(stub.hits.includes('GET /api/store/mcps'), 'hit GET /api/store/mcps');

  const items = s.locator('[data-testid="store-mcp"]');
  await items.first().waitFor();
  assert.equal(await items.count(), 3, 'three fixture MCP entries');

  const github = s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"]');
  assert.equal(await github.count(), 1, 'github entry');
  assert.ok((await github.innerText()).includes('github'), 'name shown');
  assert.ok((await github.innerText()).includes('Search repositories'), 'summary shown');
  assert.equal(await github.getAttribute('data-publisher'), 'Model Context Protocol');
  assert.equal(await github.getAttribute('data-source'), 'modelcontextprotocol/servers');
  assert.equal(await github.getAttribute('data-verified'), 'true');
  assert.equal(await github.getAttribute('data-category'), 'development');
  assert.equal(await github.locator('[data-testid="store-mcp-verified"]').count(), 1);

  assert.equal(await s.locator('[data-testid="store-mcp"][data-item-id="mcp-tag_view"]').count(), 0);
  assert.ok(!(await s.innerText()).includes('tag_view'), 'excluded tool names stay out');

  await clean(page);
});

await check('search filters the catalogue through the one search field', async () => {
  const { page } = await openApps();
  const s = section(page);
  await s.locator('[data-testid="store-mcp"]').first().waitFor();

  const search = page.getByTestId('store-search');
  assert.equal(await search.count(), 1, 'search input renders');

  await search.fill('github');
  assert.equal(await s.locator('[data-testid="store-mcp"]').count(), 1, 'search narrows to github');
  assert.equal(await s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"]').count(), 1);

  await search.fill('memory');
  assert.equal(await s.locator('[data-testid="store-mcp"]').count(), 1, 'search narrows to memory');

  await search.fill('zzz-nothing-matches');
  assert.equal(await s.locator('[data-testid="store-mcp"]').count(), 0, 'no matches');
  assert.equal(await s.locator('[data-testid="store-mcps-no-matches"]').count(), 1, 'empty match state');

  await search.fill('');
  assert.equal(await s.locator('[data-testid="store-mcp"]').count(), 3, 'clearing restores');

  await clean(page);
});

await check('install dialog offers target choice and an assistant picker; POST /api/store/install', async () => {
  const { page, stub } = await openApps({
    levels: [],
    areas: [],
    skills: [],
    clearance: 'private',
    jobs: [],
    conversations: [],
    assistants: [
      { slug: 'loso', display: 'LosOS', prompt: '', clearance: 'private', owner: 'matus', enabled: true, color: '', icon: '' },
      { slug: 'helper', display: 'Helper', prompt: '', clearance: 'private', owner: 'matus', enabled: true, color: '', icon: '' },
      { slug: 'off', display: 'Disabled', prompt: '', clearance: 'private', owner: 'matus', enabled: false, color: '', icon: '' },
    ],
  });
  const s = section(page);
  await s.locator('[data-testid="store-mcp"]').first().waitFor();

  await s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"] [data-testid="store-mcps-install"]').click();
  const dialog = page.locator('[data-testid="store-mcps-dialog"]');
  await dialog.waitFor();
  assert.equal(await dialog.count(), 1, 'dialog opens');
  assert.ok((await dialog.innerText()).includes('github'), 'item name in dialog');

  const target = dialog.locator('[data-testid="store-mcps-target"]');
  assert.equal(await target.count(), 1, 'target switcher renders');
  assert.equal(await target.locator('[data-view="assistant"]').count(), 1, 'assistant target offered');
  assert.equal(await target.locator('[data-view="box"]').count(), 1, 'box target offered');

  const picker = dialog.locator('[data-testid="store-mcps-assistant"]');
  await picker.waitFor();
  const options = await picker.locator('option').allInnerTexts();
  assert.ok(options.includes('LosOS'), 'assistant from API listed');
  assert.ok(options.includes('Helper'), 'second assistant listed');
  assert.ok(!options.includes('Disabled'), 'disabled assistant hidden');
  await picker.selectOption('helper');

  await dialog.locator('[data-testid="store-mcps-install-confirm"]').click();
  await s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"][data-installed="true"]').waitFor();
  assert.ok(stub.hits.includes('POST /api/store/install'), 'POST /api/store/install');

  await clean(page);
});

await check('install dialog gracefully falls back to fixture assistants', async () => {
  const { page } = await openApps();
  const s = section(page);
  await s.locator('[data-testid="store-mcp"]').first().waitFor();

  await s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"] [data-testid="store-mcps-install"]').click();
  const dialog = page.locator('[data-testid="store-mcps-dialog"]');
  await dialog.waitFor();
  const picker = dialog.locator('[data-testid="store-mcps-assistant"]');
  await picker.waitFor();
  const count = await picker.locator('option').count();
  assert.ok(count >= 1, 'at least one fallback assistant');
  await dialog.locator('[data-testid="store-mcps-install-confirm"]').click();
  await s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"][data-installed="true"]').waitFor();

  await clean(page);
});

await check('installed MCP renders on the compact row and DELETE /api/store/installed removes it', async () => {
  const { page, stub } = await openApps();
  const s = section(page);

  const filesystem = s.locator('[data-testid="store-mcp"][data-item-id="mcp-filesystem"]');
  await filesystem.waitFor();
  assert.equal(await filesystem.getAttribute('data-installed'), 'true', 'fixture installed MCP shown');
  assert.equal(await s.locator('[data-testid="store-mcp"][data-item-id="service-jellyfin"]').count(), 0, 'services excluded');

  const before = await s.locator('[data-testid="store-mcp"][data-installed="true"]').count();
  await filesystem.locator('[data-testid="store-mcps-remove"]').click();
  await filesystem.locator('[data-testid="store-mcps-remove"]').waitFor({ state: 'detached' });
  const after = await s.locator('[data-testid="store-mcp"][data-installed="true"]').count();
  assert.equal(after, before - 1, 'removal removes the entry');
  assert.ok(stub.hits.includes('DELETE /api/store/installed/installed-1'), 'DELETE /api/store/installed');

  await clean(page);
});

await browser.close();
await closeServer();
finish();
