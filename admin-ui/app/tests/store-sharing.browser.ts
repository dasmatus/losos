/* The app store's Tag/Assistant config sharing section, on the Apps pane.
 * Creating and revoking a share is administrators-only; anyone signed in
 * may still read a share someone handed them.
 *
 * The real dist/ bundle, with the box's APIs stubbed by page.route(). The
 * store's own transport is the shared fixture one (store/api.ts → fixtures),
 * so shares really are created, read back and listed by it — the checks see
 * what a person would.
 *
 * Covers: the config picker built from GET /api/tag (and the catalogue
 * fallback when the box cannot answer), the empty box, both share modes
 * (private repository and signed link) through the shared ToggleGroup, the
 * share that comes back with its copy button, reading a pasted token or link
 * before applying it, the share list, and revoking a row (which is local
 * only, and the UI says so).
 *
 * SCREENSHOTS=<dir> also writes the section's screenshots.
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

interface TestMe {
  name: string;
  displayName: string;
  groups: string[];
  admin: boolean;
  spareKey: boolean;
  sections: string[];
  shared: string[];
}

const USER_ME: TestMe = {
  name: 'matus',
  displayName: 'Matus',
  groups: [],
  admin: false,
  spareKey: false,
  sections: ['apps'],
  shared: [],
};

const ADMIN_ME: TestMe = {
  name: 'matus',
  displayName: 'Matus',
  groups: ['losos-admins'],
  admin: true,
  spareKey: false,
  sections: ['storage', 'apps'],
  shared: [],
};

/* A Tag screen as GET /api/tag answers it: one assistant, one skill, one
 * area, so the picker has all three kinds to filter. */
const TAG_VIEW = {
  levels: ['private', 'internal', 'public'],
  areas: [{ kind: 'mail', owner: 'matus', ref: 'inbox', level: 'internal' }],
  assistants: [
    {
      slug: 'loso',
      display: 'Loso',
      prompt: 'Answer plainly and cite what the box actually holds.',
      clearance: 'private',
      owner: 'matus',
      enabled: true,
      color: 'purple',
      icon: 'star',
    },
  ],
  skills: [
    {
      slug: 'triage',
      display: 'Triage',
      prompt: 'Sort incoming mail into three piles before reading it.',
      owner: 'matus',
      builtin: false,
    },
  ],
  clearance: 'private',
  jobs: [],
  conversations: [],
};

const EMPTY_TAG_VIEW = {
  levels: ['private', 'internal', 'public'],
  areas: [],
  assistants: [],
  skills: [],
  clearance: 'private',
  jobs: [],
  conversations: [],
};

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface OpenOptions {
  /** Who /api/me answers as. Creating a share needs an administrator. */
  me?: TestMe;
  /** What GET /api/tag answers. A number answers with that status. */
  tag?: unknown;
  /** Hold /api/tag back this long, so the loading state is observable. */
  tagDelayMs?: number;
  /** When the navigation counts as done; 'domcontentloaded' keeps a held-back
   *  request from being waited for. */
  waitUntil?: 'load' | 'domcontentloaded' | 'networkidle' | 'commit';
  shotName?: string;
}

/* A signed-in box on the Apps pane, with the box's APIs stubbed. */
async function openApps({
  me = ADMIN_ME,
  tag = TAG_VIEW,
  tagDelayMs = 0,
  waitUntil = 'networkidle',
  shotName,
}: OpenOptions = {}): Promise<Page> {
  const page = await browser.newPage({
    viewport: { width: 1280, height: 900 },
    locale: 'en-US',
    permissions: ['clipboard-read', 'clipboard-write'],
  });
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
  await page.route('**/api/user-apps', (route) =>
    json(route, 200, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );
  await page.route('**/api/tag', async (route) => {
    if (tagDelayMs > 0) await new Promise((resolve) => setTimeout(resolve, tagDelayMs));
    if (typeof tag === 'number') return route.fulfill({ status: tag, contentType: 'application/json', body: '{}' });
    return json(route, 200, tag);
  });
  await stubStoreApi(page);

  await page.goto(origin + '/apps?view=sharing', { waitUntil });
  const section = page.getByTestId('store-sharing-section');
  await section.waitFor();

  if (SHOTS !== null && shotName !== undefined) {
    await section.scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${SHOTS}/${shotName}.png`, fullPage: true });
  }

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

/** The token of the share the section last made. */
async function createdToken(page: Page): Promise<string> {
  const token = await page.getByTestId('store-sharing-created-token').textContent();
  assert.ok(token !== null && token !== '', 'the created share shows its token');
  return token.trim();
}

// ── The section, its scope and its picker ──────────────────────────────────

await check('non-admin can import a share but cannot compose or revoke', async () => {
  const page = await openApps({ me: USER_ME, shotName: 'apps-store-sharing-user' });
  const section = page.getByTestId('store-sharing-section');
  assert.equal(await section.count(), 1, 'section renders');
  assert.equal(await section.getAttribute('data-scope'), 'user', 'user scope');
  assert.equal(await page.getByTestId('store-sharing-compose').count(), 0, 'no compose form');
  assert.equal(await page.getByTestId('store-sharing-admin-only').count(), 1, 'administrator-only notice');
  assert.equal(await page.getByTestId('store-sharing-import').count(), 1, 'import stays');
  assert.equal(await page.getByTestId('store-sharing-revoke').count(), 0, 'no revoke');
  await clean(page);
});

await check('config picker lists the box’s assistants, skills and areas from /api/tag', async () => {
  const page = await openApps();
  const select = page.getByTestId('store-sharing-config');
  await select.waitFor();

  const options = await select.locator('option').allTextContents();
  assert.deepEqual(options, ['Loso', 'Triage', 'mail · inbox'], 'one option per config');

  const kinds = await select.locator('option').evaluateAll((nodes) =>
    nodes.map((node) => node.getAttribute('data-kind')),
  );
  assert.deepEqual(kinds, ['assistant', 'skill', 'area'], 'each option carries its kind');

  const summary = page.getByTestId('store-sharing-config-summary');
  assert.equal(await summary.getAttribute('data-origin'), 'tag', 'the pick comes from this box');
  const text = (await summary.textContent()) ?? '';
  assert.ok(text.includes('From this box'), 'the row says where the config came from');
  assert.ok(text.includes('private'), 'the clearance is shown beside it');
  assert.equal(await page.getByTestId('store-sharing-fallback').count(), 0, 'no fallback notice');
  await clean(page);
});

await check('category filter is the shared ToggleGroup, and narrows the picker', async () => {
  const page = await openApps();
  const filter = page.getByTestId('store-sharing-filter');
  assert.equal(await filter.getAttribute('role'), 'radiogroup', 'a radio group');
  const label = await filter.getAttribute('aria-label');
  assert.equal(label, 'Config kind', 'aria-label from useT()');

  const views = await filter.locator('[data-view]').evaluateAll((nodes) =>
    nodes.map((node) => node.getAttribute('data-view')),
  );
  assert.deepEqual(views, ['all', 'assistant', 'skill', 'area'], 'one item per kind, all first');
  assert.equal(await filter.locator('[data-view="all"]').getAttribute('aria-checked'), 'true', 'all by default');

  await filter.locator('[data-view="skill"]').click();
  assert.equal(await filter.locator('[data-view="skill"]').getAttribute('aria-checked'), 'true', 'skill picked');
  const options = await page.getByTestId('store-sharing-config').locator('option').allTextContents();
  assert.deepEqual(options, ['Triage'], 'only skills remain');
  await clean(page);
});

await check('loading state is shown while the box reads its configs', async () => {
  const page = await openApps({ tagDelayMs: 1500, waitUntil: 'domcontentloaded' });
  assert.equal(await page.getByTestId('store-sharing-config').count(), 0, 'no picker yet');
  assert.ok(
    (await page.getByText(/Reading this box.s configs/).count()) >= 1,
    'loading line shown',
  );
  await page.getByTestId('store-sharing-config').waitFor({ timeout: 5000 });
  assert.equal(await page.getByTestId('store-sharing-config').locator('option').count(), 3, 'picker arrives');
  await clean(page);
});

await check('a box that cannot be read falls back to the catalogue, and says so', async () => {
  const page = await openApps({ tag: 500 });
  await page.getByTestId('store-sharing-fallback').waitFor();
  const text = (await page.getByTestId('store-sharing-fallback').textContent()) ?? '';
  assert.ok(text.includes('catalogue'), 'the notice names the fallback');
  const summary = page.getByTestId('store-sharing-config-summary');
  assert.equal(await summary.getAttribute('data-origin'), 'catalogue', 'the pick is a catalogue config');
  const options = await page.getByTestId('store-sharing-config').locator('option').allTextContents();
  assert.deepEqual(options, ['Assistant starter'], 'the catalogue config is offered');
  await clean(page);
});

await check('a box with nothing to share says so', async () => {
  const page = await openApps({ tag: EMPTY_TAG_VIEW });
  await page.getByTestId('store-sharing-empty').waitFor();
  const text = (await page.getByTestId('store-sharing-empty').textContent()) ?? '';
  assert.ok(text.includes('Nothing to share yet'), 'empty title');
  assert.equal(await page.getByTestId('store-sharing-config').count(), 0, 'no picker');
  await clean(page);
});

// ── Both share modes ──────────────────────────────────────────────────────

await check('share mode is the shared ToggleGroup: repos by default, link with an expiry', async () => {
  const page = await openApps();
  const mode = page.getByTestId('store-sharing-mode');
  assert.equal(await mode.getAttribute('role'), 'radiogroup', 'a radio group');
  assert.equal(await mode.getAttribute('aria-label'), 'Share mode', 'aria-label from useT()');
  assert.equal(await mode.locator('[data-view="repos"]').getAttribute('aria-checked'), 'true', 'repos first');
  assert.equal(await page.getByTestId('store-sharing-repo').count(), 1, 'repository field for git');
  assert.equal(await page.getByTestId('store-sharing-expiry').count(), 0, 'no expiry for git');

  await mode.locator('[data-view="link"]').click();
  assert.equal(await mode.locator('[data-view="link"]').getAttribute('aria-checked'), 'true', 'link picked');
  assert.equal(await page.getByTestId('store-sharing-expiry').count(), 1, 'expiry offered for link');
  assert.equal(await page.getByTestId('store-sharing-repo').count(), 0, 'no repository for link');

  await mode.locator('[data-view="repos"]').click();
  assert.equal(await page.getByTestId('store-sharing-repo').count(), 1, 'back to the repository field');
  await clean(page);
});

await check('an invalid repository address is refused before anything is sent', async () => {
  const page = await openApps();
  const repo = page.getByTestId('store-sharing-repo');
  await repo.fill('not a repository');
  await page.getByTestId('store-sharing-repo-error').waitFor();
  assert.equal(
    (await page.getByTestId('store-sharing-repo-error').textContent()) ?? '',
    'Enter a repository address: https://, ssh:// or git@host:path.',
    'the error names the accepted forms',
  );
  assert.equal(await page.getByTestId('store-sharing-create').isDisabled(), true, 'create stays disabled');

  await repo.fill('https://git.example.org/matus/loso-config.git');
  assert.equal(await page.getByTestId('store-sharing-repo-error').count(), 0, 'the error goes away');
  assert.equal(await page.getByTestId('store-sharing-create').isDisabled(), false, 'create is offered');
  await clean(page);
});

// ── What a share hands back ───────────────────────────────────────────────

await check('repos mode: creating a share shows the repository and a copy button', async () => {
  const page = await openApps({ shotName: 'apps-store-sharing' });
  await page.getByTestId('store-sharing-repo').fill('https://git.example.org/matus/loso-config.git');
  await page.getByTestId('store-sharing-create').click();

  const created = page.getByTestId('store-sharing-created');
  await created.waitFor();
  assert.equal(await created.getAttribute('data-mode'), 'repos', 'created as a private repository');
  assert.equal(
    (await page.getByTestId('store-sharing-created-value').textContent()) ?? '',
    'https://git.example.org/matus/loso-config.git',
    'the repository is what came back',
  );
  assert.ok((await createdToken(page)) !== '', 'the token is shown too');
  const createdCopy = created.getByTestId('store-sharing-copy');
  assert.equal(await createdCopy.count(), 1, 'copy-to-clipboard is offered');

  // The copy button copies the repository address and says it did.
  await createdCopy.click();
  await page.getByText('Copied').first().waitFor();
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  assert.equal(copied, 'https://git.example.org/matus/loso-config.git', 'the clipboard holds it');

  if (SHOTS !== null) {
    const section = page.getByTestId('store-sharing-section');
    await section.scrollIntoViewIfNeeded();
    await section.screenshot({ path: `${SHOTS}/apps-store-sharing-created.png` });
  }
  await clean(page);
});

await check('link mode: creating a share shows the signed link and its expiry', async () => {
  const page = await openApps();
  await page.getByTestId('store-sharing-mode').locator('[data-view="link"]').click();
  await page.getByTestId('store-sharing-expiry').selectOption('month');
  await page.getByTestId('store-sharing-create').click();

  const created = page.getByTestId('store-sharing-created');
  await created.waitFor();
  assert.equal(await created.getAttribute('data-mode'), 'link', 'created as a signed link');
  const value = (await page.getByTestId('store-sharing-created-value').textContent()) ?? '';
  assert.ok(/^\/api\/store\/share\/share-\d+#sig-share-\d+$/.test(value), `a signed link: ${value}`);
  const text = (await created.textContent()) ?? '';
  assert.ok(text.includes('Expires'), 'the expiry is shown');
  assert.ok(text.includes('Signature') === false, 'the signature is not printed twice');
  await clean(page);
});

// ── Reading a share someone handed over ───────────────────────────────────

await check('import: a bad token is refused, a real one gives a readable preview', async () => {
  const page = await openApps();
  await page.getByTestId('store-sharing-mode').locator('[data-view="link"]').click();
  await page.getByTestId('store-sharing-create').click();
  await page.getByTestId('store-sharing-created').waitFor();
  const token = await createdToken(page);
  const url = (await page.getByTestId('store-sharing-created-value').textContent()) ?? '';

  const field = page.getByTestId('store-sharing-import');
  await field.fill('share-does-not-exist');
  await page.getByTestId('store-sharing-import-fetch').click();
  await page.getByTestId('store-sharing-import-error').waitFor();
  assert.equal(
    (await page.getByTestId('store-sharing-import-error').textContent()) ?? '',
    'no such share: share-does-not-exist',
    'the box’s own words are shown',
  );
  assert.equal(await page.getByTestId('store-sharing-import-preview').count(), 0, 'nothing previewed');

  // A pasted link is read as the token inside it.
  await field.fill(url);
  await page.getByTestId('store-sharing-import-fetch').click();
  const preview = page.getByTestId('store-sharing-import-preview');
  await preview.waitFor();
  assert.equal(await preview.getAttribute('data-mode'), 'link', 'the preview says how it travels');
  const text = (await preview.textContent()) ?? '';
  assert.ok(text.includes('Loso'), 'the preview names the config');
  assert.ok(text.includes('Signed link'), 'and its mode');
  assert.ok(text.includes(token), 'and the address it was read from');

  await page.getByTestId('store-sharing-import-apply').click();
  await preview.waitFor({ state: 'detached' });
  const row = page.locator(`[data-testid="store-sharing-share"][data-token="${token}"]`);
  assert.equal(await row.count(), 1, 'the imported share is in the list');
  assert.ok(((await row.textContent()) ?? '').includes('Imported'), 'marked as imported');
  await clean(page);
});

await check('import: a link that carries no token is refused', async () => {
  const page = await openApps();
  await page.getByTestId('store-sharing-import').fill('https://example.org/not-a-share');
  await page.getByTestId('store-sharing-import-fetch').click();
  await page.getByTestId('store-sharing-import-error').waitFor();
  assert.equal(
    (await page.getByTestId('store-sharing-import-error').textContent()) ?? '',
    'That is not a share link, a token, or JSON holding one.',
    'the validation message',
  );
  await clean(page);
});

// ── The list ──────────────────────────────────────────────────────────────

await check('the list starts empty and says what revoking can and cannot do', async () => {
  const page = await openApps();
  await page.getByTestId('store-sharing-list-empty').waitFor();
  const caption = (await page.getByTestId('store-sharing-section').textContent()) ?? '';
  assert.ok(caption.includes('These are the shares this box currently holds.'), 'list is from the box');
  assert.ok(caption.includes('Revoking deletes the share on this box'), 'revoke hits the box');
  await clean(page);
});

await check('shares are listed, and revoking takes a row off the screen', async () => {
  const page = await openApps();

  await page.getByTestId('store-sharing-repo').fill('https://git.example.org/matus/first.git');
  await page.getByTestId('store-sharing-create').click();
  await page.getByTestId('store-sharing-created').waitFor();
  const first = await createdToken(page);

  await page.getByTestId('store-sharing-mode').locator('[data-view="link"]').click();
  await page.getByTestId('store-sharing-create').click();
  const link = page.locator('[data-testid="store-sharing-created"][data-mode="link"]');
  await link.waitFor();
  const second = await createdToken(page);

  const rows = page.locator('[data-testid="store-sharing-share"]');
  await rows.nth(1).waitFor();
  assert.equal(await rows.count(), 2, 'both shares are listed');
  assert.equal(await rows.first().getAttribute('data-token'), second, 'the newest is first');
  assert.equal(await rows.nth(1).getAttribute('data-token'), first, 'the older one follows');

  await rows.first().getByTestId('store-sharing-revoke').click();
  await page.locator(`[data-testid="store-sharing-share"][data-token="${second}"]`).waitFor({ state: 'detached' });
  assert.equal(await rows.count(), 1, 'one row left');
  assert.equal(await page.locator(`[data-token="${second}"]`).count(), 0, 'the revoked share is gone');
  assert.equal(await page.locator(`[data-token="${first}"]`).count(), 1, 'the other stays');
  await clean(page);
});

await browser.close();
await closeServer();
finish();
