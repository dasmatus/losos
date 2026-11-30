/* Store: MCPs section (user scope).
 *
 * The real dist/ bundle, APIs stubbed with page.route(); the app-store
 * itself is fixture-backed (src/store/fixtures.ts), so no /api/store
 * stubbing is needed. Checks catalogue rendering, category switching,
 * search filtering, the install dialog with its assistant picker, and the
 * installed-MCP list with removal. Every check also fails on a page error
 * or CSP violation.
 */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes, type ShellMe } from './harness.ts';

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

/* A signed-in box on the Apps pane; APIs stubbed. `tag` answers /api/tag. */
async function openApps(tag?: unknown): Promise<Page> {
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

  await shellRoutes(page, ME);
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/apps', (route) => json(route, 200, { available: true, sharedAvailable: false, apps: [] }));
  await page.route('**/api/user-apps', (route) =>
    json(route, 200, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );
  if (tag !== undefined) {
    await page.route('**/api/tag', (route) => json(route, 200, tag));
  }

  await page.goto(origin + '/apps', { waitUntil: 'networkidle' });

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

const section = (page: Page) => page.getByTestId('store-mcps-section');

// ── Catalogue render ────────────────────────────────────────────────────────

await check('catalogue renders from listStoreMcps with name, summary, publisher, source, verified, category', async () => {
  const page = await openApps();
  const s = section(page);
  assert.equal(await s.count(), 1, 'section renders');
  assert.equal(await s.getAttribute('data-scope'), 'user', 'user scope');

  const items = s.locator('[data-testid="store-mcp"]');
  await items.first().waitFor();
  assert.equal(await items.count(), 3, 'three fixture MCP entries');

  const github = s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"]');
  assert.equal(await github.count(), 1, 'github entry');
  assert.ok((await github.innerText()).includes('github'), 'name shown');
  assert.ok((await github.innerText()).includes('Search repositories'), 'summary shown');
  assert.ok((await github.innerText()).includes('Model Context Protocol'), 'publisher shown');
  assert.ok((await github.innerText()).includes('modelcontextprotocol/servers'), 'source shown');
  assert.equal(await github.locator('[data-testid="store-mcp-verified"]').count(), 1, 'verified state shown');
  assert.ok((await github.innerText()).toLowerCase().includes('development'), 'category shown');

  // own already-implemented tools are never re-added
  assert.equal(await s.locator('[data-testid="store-mcp"][data-item-id="mcp-tag_view"]').count(), 0);
  assert.ok(!(await s.innerText()).includes('tag_view'), 'excluded tool names stay out');

  await clean(page);
});

// ── Category switching ──────────────────────────────────────────────────────

await check('category switcher on ToggleGroup filters the catalogue', async () => {
  const page = await openApps();
  const s = section(page);
  await s.locator('[data-testid="store-mcp"]').first().waitFor();

  const group = s.locator('[data-testid="store-mcps-category"]');
  assert.equal(await group.count(), 1, 'category switcher renders');
  assert.equal(await group.getAttribute('role'), 'radiogroup', 'ToggleGroup semantics');
  assert.ok((await group.getAttribute('aria-label'))?.length !== 0, 'aria-label present');

  // "all" starts selected; fixture categories are offered
  assert.equal(await group.locator('[data-view="all"][aria-checked="true"]').count(), 1, 'all selected');
  for (const cat of ['files', 'development', 'memory']) {
    assert.equal(await group.locator(`[data-view="${cat}"]`).count(), 1, `category ${cat} offered`);
  }

  await group.locator('[data-view="development"]').click();
  assert.equal(await group.locator('[data-view="development"][aria-checked="true"]').count(), 1, 'development selected');
  assert.equal(await s.locator('[data-testid="store-mcp"]').count(), 1, 'one item in development');
  assert.equal(await s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"]').count(), 1, 'github in development');

  await group.locator('[data-view="all"]').click();
  assert.equal(await s.locator('[data-testid="store-mcp"]').count(), 3, 'all restores every item');

  await clean(page);
});

// ── Search filtering ────────────────────────────────────────────────────────

await check('search filters the catalogue', async () => {
  const page = await openApps();
  const s = section(page);
  await s.locator('[data-testid="store-mcp"]').first().waitFor();

  const search = s.locator('[data-testid="store-mcps-search"]');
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

// ── Install dialog with assistant picker ────────────────────────────────────

await check('install dialog offers target choice and an assistant picker', async () => {
  const page = await openApps({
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

  // install target choice
  const target = dialog.locator('[data-testid="store-mcps-target"]');
  assert.equal(await target.count(), 1, 'target switcher renders');
  assert.equal(await target.locator('[data-view="assistant"]').count(), 1, 'assistant target offered');
  assert.equal(await target.locator('[data-view="box"]').count(), 1, 'box target offered');

  // assistant picker sourced from /api/tag
  const picker = dialog.locator('[data-testid="store-mcps-assistant"]');
  await picker.waitFor();
  const options = await picker.locator('option').allInnerTexts();
  assert.ok(options.includes('LosOS'), 'assistant from API listed');
  assert.ok(options.includes('Helper'), 'second assistant listed');
  assert.ok(!options.includes('Disabled'), 'disabled assistant hidden');
  await picker.selectOption('helper');

  await dialog.locator('[data-testid="store-mcps-install-confirm"]').click();

  // installed list picks it up for that assistant
  const installed = s.locator('[data-testid="store-mcp-installed"][data-item-id="mcp-github"]');
  await installed.first().waitFor();
  assert.ok((await installed.first().innerText()).includes('Helper') || (await installed.first().innerText()).includes('helper'), 'assistant shown on installed entry');

  await clean(page);
});

await check('install dialog gracefully falls back to fixture assistants', async () => {
  const page = await openApps(); // /api/tag answers {} — no assistants
  const s = section(page);
  await s.locator('[data-testid="store-mcp"]').first().waitFor();

  await s.locator('[data-testid="store-mcp"][data-item-id="mcp-github"] [data-testid="store-mcps-install"]').click();
  const dialog = page.locator('[data-testid="store-mcps-dialog"]');
  await dialog.waitFor();
  const picker = dialog.locator('[data-testid="store-mcps-assistant"]');
  await picker.waitFor();
  const count = await picker.locator('option').count();
  assert.ok(count >= 1, 'at least one fallback assistant');
  // can still install on a specific assistant
  await dialog.locator('[data-testid="store-mcps-install-confirm"]').click();
  await s.locator('[data-testid="store-mcp-installed"][data-item-id="mcp-github"]').first().waitFor();

  await clean(page);
});

// ── Installed list + remove ─────────────────────────────────────────────────

await check('installed MCP list renders and removes via removeStoreInstalled', async () => {
  const page = await openApps();
  const s = section(page);

  const list = s.locator('[data-testid="store-mcps-installed-list"]');
  await list.waitFor();
  const rows = s.locator('[data-testid="store-mcp-installed"]');
  await rows.first().waitFor();
  // only MCP kind in the installed-MCP list; the fixture service is not shown
  const before = await rows.count();
  assert.ok(before >= 1, 'fixture installed MCP shown');
  assert.equal(await s.locator('[data-testid="store-mcp-installed"][data-item-id="service-jellyfin"]').count(), 0, 'services excluded');
  assert.equal(await s.locator('[data-testid="store-mcp-installed"][data-item-id="mcp-filesystem"]').count(), 1, 'installed filesystem shown');

  await s.locator('[data-testid="store-mcp-installed"][data-item-id="mcp-filesystem"] [data-testid="store-mcps-remove"]').click();
  await s.locator('[data-testid="store-mcp-installed"][data-item-id="mcp-filesystem"]').waitFor({ state: 'detached' });
  const after = await s.locator('[data-testid="store-mcp-installed"]').count();
  assert.equal(after, before - 1, 'removal removes the entry');

  await clean(page);
});

await browser.close();
await closeServer();
finish();
