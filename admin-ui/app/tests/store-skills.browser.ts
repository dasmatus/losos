/* The Skills section of the app store.
 *
 * The real dist/ bundle, APIs stubbed with page.route(). Checks the default
 * skill repositories, the Anthropic document-skill exclusions, the category
 * and search filters, the custom repository input and its validation, and an
 * install/remove round trip through the fixture transport. Every check also
 * fails on a page error or CSP violation.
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

const ME = {
  name: 'matus',
  displayName: 'Matus',
  groups: ['losos-admins'],
  admin: true,
  spareKey: false,
  sections: ['storage', 'apps'],
  shared: [],
};

const TAG = {
  assistants: [
    {
      slug: 'loso',
      display: 'Loso',
      prompt: '',
      clearance: 'private',
      owner: 'matus',
      enabled: true,
      color: '',
      icon: '',
    },
  ],
};

const DEFAULT_SOURCES = [
  'backnotprop/pstack',
  'mattpocock/skills',
  'anthropics/skills',
  'openai/plugins',
  'openai/skills',
  'dasmatus/dots',
] as const;

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* A signed-in box on the Apps pane; APIs stubbed. */
async function openSkills(): Promise<Page> {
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
  await page.route('**/api/me', (route) => json(route, 200, ME));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/apps', (route) => json(route, 200, { available: true, sharedAvailable: false, apps: [] }));
  await page.route('**/api/apps/search**', (route) =>
    json(route, 200, { sources: [], results: [] }),
  );
  await page.route('**/api/user-apps', (route) =>
    json(route, 200, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );
  await page.route('**/api/tag', (route) => json(route, 200, TAG));
  await stubStoreApi(page);

  await page.goto(origin + '/apps?view=skills', { waitUntil: 'networkidle' });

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

// ── Default repositories ──────────────────────────────────────────────────

await check('default skill repositories render with their sources', async () => {
  const page = await openSkills();
  assert.equal(await page.getByTestId('store-skills-section').count(), 1, 'skills section renders');
  for (const source of DEFAULT_SOURCES) {
    assert.equal(await page.locator(`[data-repo="${source}"]`).count(), 1, `${source} renders`);
  }
  assert.equal(
    await page.locator('[data-repo="openai/skills"]').getAttribute('data-subpath'),
    'skills/.curated',
    'curated OpenAI skills keep their compatibility subpath',
  );
  assert.equal(
    await page.locator('[data-repo="backnotprop/pstack"] [data-skill-name="code-review"]').count(),
    1,
    'per-skill name renders',
  );
  assert.ok(
    (await page.locator('[data-repo="backnotprop/pstack"] [data-skill-name="code-review"]').innerText()).includes(
      "Review a change",
    ),
    'per-skill description renders',
  );
  await clean(page);
});

// ── Anthropic's document skills stay out ──────────────────────────────────

await check('Anthropic document-format skills do not appear', async () => {
  const page = await openSkills();
  for (const name of ['docx', 'pdf', 'pptx', 'xlsx']) {
    assert.equal(await page.locator(`[data-skill-name="${name}"]`).count(), 0, `${name} is excluded`);
  }
  assert.equal(
    await page.locator('[data-repo="anthropics/skills"] [data-skill-name="brand-guidelines"]').count(),
    1,
    'a general-purpose Anthropic skill remains',
  );
  await clean(page);
});

// ── Category and search filtering ─────────────────────────────────────────

await check('category filter shows only that category', async () => {
  const page = await openSkills();
  const filter = page.getByTestId('skill-category-filter');
  await filter.getByRole('radio', { name: 'Engineering' }).click();
  await page.waitForFunction(() => {
    const items = Array.from(document.querySelectorAll('[data-testid="skill-item"]'));
    return items.length > 0 && items.every((item) => item.getAttribute('data-category') === 'engineering');
  });
  const categories = await page
    .locator('[data-testid="skill-item"]')
    .evaluateAll((items) => items.map((item) => item.getAttribute('data-category')));
  assert.ok(categories.length > 0, 'engineering skills remain');
  assert.ok(categories.every((category) => category === 'engineering'), 'only engineering skills remain');
  await clean(page);
});

await check('search narrows the catalogue and shows an empty state', async () => {
  const page = await openSkills();
  const search = page.getByTestId('skill-search');
  await search.fill('typescript');
  await page.waitForFunction(() => {
    const repos = Array.from(document.querySelectorAll('[data-repo]'));
    return repos.length === 1 && repos[0]?.getAttribute('data-repo') === 'mattpocock/skills';
  });
  assert.equal(await page.locator('[data-repo="mattpocock/skills"]').count(), 1);
  assert.equal(await page.locator('[data-testid="skill-item"]').count(), 2, 'two matching skills');

  await search.fill('no-such-skill-xyz');
  await page.getByTestId('skill-empty').waitFor();
  assert.equal(await page.getByTestId('skill-empty').count(), 1, 'empty state shows');
  await clean(page);
});

// ── Custom repository input ───────────────────────────────────────────────

await check('custom repository input validates and adds a repository', async () => {
  const page = await openSkills();
  const input = page.getByTestId('skill-repo-input');
  const add = page.getByTestId('skill-repo-add');

  await input.fill('not-a-repo');
  await add.click();
  await page.getByTestId('skill-repo-error').waitFor();
  assert.equal(await page.locator('[data-repo="octo/skills"]').count(), 0, 'invalid input adds nothing');

  await input.fill('octo/skills/skills#main');
  await add.click();
  await page.locator('[data-repo="octo/skills"]').waitFor();
  assert.equal(await page.getByTestId('skill-repo-error').count(), 0, 'error clears after a valid add');
  assert.equal(await page.locator('[data-repo="octo/skills"]').count(), 1, 'repository appears');
  assert.equal(
    await page.locator('[data-repo="octo/skills"] [data-testid="skill-item"]').count(),
    1,
    'its skill appears',
  );
  assert.equal(
    await page.locator('[data-repo="octo/skills"]').getAttribute('data-subpath'),
    'skills',
    'the subpath is kept',
  );

  await input.fill('octo/skills');
  await add.click();
  await page.getByTestId('skill-repo-error').waitFor();
  assert.equal(await page.locator('[data-repo="octo/skills"]').count(), 1, 'duplicate is not added twice');
  await clean(page);
});

// ── Install and remove ────────────────────────────────────────────────────

await check('installs a selected skill to an assistant and removes it', async () => {
  const page = await openSkills();
  const skill = page.locator('[data-skill-name="brand-guidelines"]');
  await skill.locator('input[type="checkbox"]').check();

  await page.getByTestId('skill-assistant-select').waitFor();
  await page.getByTestId('skill-assistant-select').selectOption('loso');

  await page.getByTestId('skill-install').click();
  const installed = page.locator(
    '[data-testid="skill-installed-item"][data-skill-name="brand-guidelines"]',
  );
  await installed.waitFor();
  assert.equal(await installed.count(), 1, 'installed skill is listed');
  assert.ok((await installed.innerText()).includes('loso'), 'installed row names the assistant');

  await page.getByTestId('skill-remove').first().click();
  await page.getByTestId('skill-installed-empty').waitFor();
  assert.equal(await page.getByTestId('skill-installed-item').count(), 0, 'removed skill is gone');
  await clean(page);
});

await browser.close();
await closeServer();
finish();
