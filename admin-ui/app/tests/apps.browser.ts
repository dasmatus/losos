/* The installed apps on the Store page, and what is no longer there.
 *
 * The real dist/ bundle under the admin page's CSP, the API stubbed with
 * page.route(). New apps come from the store; the pane lists what runs,
 * opens it on its own port and removes it after a confirmation. The Helm
 * catalogue search is gone, and nothing on the page asks for it. Every
 * check also fails on a page error or a CSP violation.
 *
 * SCREENSHOTS=<dir> also writes the screens the pull request shows. */

import type { Locator, Page, Route } from 'playwright';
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

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/** What GET /api/apps answers with. */
interface AppRecord {
  release: string;
  kind: 'chart' | 'compose';
  title: string | null;
  runAs: string;
  frontPort: number;
  appPort: number | null;
  phase: string;
  message: string | null;
  updatedAt: number;
}

const MADE: AppRecord = {
  release: 'notes',
  kind: 'compose',
  title: 'Notes',
  runAs: 'notshared',
  frontPort: 30001,
  appPort: 8097,
  phase: 'running',
  message: null,
  updatedAt: 1,
};

/* A chart an older box installed: it still runs, and can only be removed. */
const OLD_CHART: AppRecord = { ...MADE, release: 'jellyfin', kind: 'chart', title: null, frontPort: 30000 };

const SETTINGS = {
  sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false, clusterEnable: false,
  shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00', hardeningApparmor: false,
  hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false,
};

/* A signed-in box on the Apps pane. Removals are recorded in `writes`, and
 * every path the page asks for in `asked`. */
async function open(apps: AppRecord[] = [], locale = 'en-US') {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale });
  const errors: string[] = [];
  const asked: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('request', (r) => asked.push(new URL(r.url()).pathname));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  });
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), TOKEN);

  let current = { available: true, apps: structuredClone(apps) };
  const writes: unknown[] = [];
  const authed = (route: Route) => route.request().headers()['authorization'] === `Bearer ${TOKEN}`;
  const guard = (fn: (route: Route) => Promise<void>) => (route: Route) =>
    authed(route) ? fn(route) : json(route, 401, { error: 'unauthorized' });

  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/settings', guard((route) => json(route, 200, SETTINGS)));
  await page.route('**/api/state', guard((route) => json(route, 200, { mode: 'local', sharing: false })));
  await page.route('**/api/status', guard((route) => json(route, 200, { state: 'idle', progress: 0, message: '' })));
  await page.route('**/api/apps', guard((route) => json(route, 200, current)));
  await page.route('**/api/apps/remove', guard((route) => {
    const body = route.request().postDataJSON();
    writes.push(body);
    current = {
      ...current,
      apps: current.apps.map((a) => (a.release === body.release ? { ...a, phase: 'removing' } : a)),
    };
    return json(route, 200, current.apps.find((a) => a.release === body.release));
  }));

  await page.goto(origin + '/apps', { waitUntil: 'networkidle' });
  const atLoad = await page.evaluate(() => window.__violations.length);
  const clean = async () => {
    const seen = (await page.evaluate(() => window.__violations)).slice(atLoad);
    assert.deepEqual(errors, [], 'page errors');
    assert.deepEqual(seen, [], 'CSP violations: ' + JSON.stringify(seen));
  };
  return { page, writes, asked, clean };
}

const shot = async (target: Page | Locator, name: string) => {
  if (SHOTS !== null) await target.screenshot({ path: `${SHOTS}/${name}.png` });
};
const rowOf = (page: Page, release: string) => page.locator(`[data-testid=box-app][data-release=${release}]`).innerText();

console.log('admin-ui installed apps checks');

await check('the pane has no catalogue search and never asks for one', async () => {
  const { page, asked, clean } = await open([MADE]);
  await page.getByRole('heading', { name: 'Installed apps' }).waitFor();
  const text = await page.locator('main').innerText();
  assert.doesNotMatch(text, /Find more|Search for an app/);
  assert.equal(await page.getByTestId('catalogue-search').count(), 0);
  // The command palette used to search the catalogue too.
  await page.keyboard.press('Control+Shift+P');
  await page.getByRole('combobox').fill('jellyfin');
  await page.waitForTimeout(600);
  assert.deepEqual(asked.filter((p) => /^\/api\/apps\/(search|chart|install)/.test(p)), []);
  await page.keyboard.press('Escape');
  await shot(page.locator('main'), 'pane');
  await clean();
  await page.close();
});

await check('an installed app opens on its own port and is removed after a confirmation', async () => {
  const { page, writes, clean } = await open([MADE]);
  await page.getByRole('heading', { name: 'Installed apps' }).waitFor();
  const link = page.getByRole('link', { name: 'Open' });
  assert.equal(await link.getAttribute('href'), 'http://127.0.0.1:30001/');
  const text = await page.locator('main').innerText();
  assert.match(await rowOf(page, 'notes'), /Notes\s+Running\s+notshared/);
  // The page never names what runs an app.
  assert.doesNotMatch(text, /podman|compose|kube|helm|quadlet/i);
  assert.equal(await page.getByRole('button', { name: 'Change' }).count(), 0);
  await shot(page.locator('main'), 'installed');

  await page.getByRole('button', { name: 'Remove' }).click();
  const confirm = page.locator('dialog[open]');
  await confirm.getByRole('heading', { name: 'Remove notes?' }).waitFor();
  assert.match(await confirm.innerText(), /Its data stays in \/home\/notshared\/data\/apps\/notes/);
  assert.equal(writes.length, 0, 'removed before the confirmation');
  await confirm.getByRole('button', { name: 'Remove' }).click();
  await page.getByText('Removing', { exact: true }).waitFor();
  assert.deepEqual(writes, [{ release: 'notes' }]);
  await clean();
  await page.close();
});

await check('a chart an older box installed is listed and can only be removed', async () => {
  const { page, writes, clean } = await open([OLD_CHART, MADE]);
  await page.getByRole('heading', { name: 'Installed apps' }).waitFor();
  assert.match(await rowOf(page, 'jellyfin'), /jellyfin\s+Running\s+notshared/);
  assert.equal(await page.getByRole('button', { name: 'Change' }).count(), 0);
  await page.getByRole('button', { name: 'Remove' }).first().click();
  const confirm = page.locator('dialog[open]');
  await confirm.getByRole('heading', { name: 'Remove jellyfin?' }).waitFor();
  await confirm.getByRole('button', { name: 'Remove' }).click();
  await page.getByText('Removing', { exact: true }).waitFor();
  assert.deepEqual(writes, [{ release: 'jellyfin' }]);
  await clean();
  await page.close();
});

await check('the list and the confirmation speak Slovak and German', async () => {
  for (const [locale, heading, remove] of [
    ['sk-SK', 'Nainštalované aplikácie', 'Odstrániť notes?'],
    ['de-DE', 'Installierte Apps', 'notes entfernen?'],
  ] as const) {
    const { page, clean } = await open([MADE], locale);
    await page.getByRole('heading', { name: heading }).waitFor();
    await page.locator('main').getByRole('button', { name: /Odstrániť|Entfernen/ }).click();
    await page.locator('dialog[open]').getByRole('heading', { name: remove }).waitFor();
    await clean();
    await page.close();
  }
});

await check('with nothing installed the pane draws no empty list', async () => {
  const { page, clean } = await open([]);
  await page.locator('main').waitFor();
  assert.equal(await page.getByRole('heading', { name: 'Installed apps' }).count(), 0);
  assert.equal(await page.getByTestId('accordion-cloud').count(), 0);
  await clean();
  await page.close();
});

await browser.close();
await closeServer();
finish();
