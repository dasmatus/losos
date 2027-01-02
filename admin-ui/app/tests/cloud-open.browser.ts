/* LosOS Cloud opening files and naming its window, and the banner for a
 * browser that does not trust the box's certificate: a .canvas row links
 * to Diagrams' own page rather than a route inside Cloud, a document's name
 * leaves the window's title with the document, and a service worker refused
 * for the certificate offers to trust the box instead of installing. */

import assert from './assert.ts';
import type { Page } from 'playwright';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function entry(id: number, name: string, dir = false) {
  return { id, path: name, name, dir, size: 600, mtime: 1_700_000_000, etag: `e${id}`, mime: '', favorite: false };
}

async function cloudRoutes(page: Page): Promise<void> {
  const json = (body: unknown) => ({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
  await shellRoutes(page);
  await page.route('**/cloud/api/**', (route) => route.fulfill(json({})));
  await page.route('**/cloud/api/files?path=**', (route) =>
    route.fulfill(json({ folder: entry(1, '', true), entries: [entry(2, 'Diagram.canvas'), entry(3, 'talk.paperx'), entry(4, 'Pets.canvasx')] })),
  );
  await page.route('**/cloud/api/notes/vault**', (route) =>
    route.fulfill(
      json({ root: 'Notes', name: 'Notes', folderId: 1, notes: [{ id: 4, path: 'a.md', size: 6, mtime: 1, etag: 'e4', title: null, aliases: [], tags: [], links: [], private: false }], canvases: [], files: [], folders: [] }),
    ),
  );
}

await check('a .canvas file opens Diagrams in this window, not a page inside Cloud', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 } });
  const page = await context.newPage();
  await cloudRoutes(page);
  await page.goto(`${origin}/cloud/files`);
  const link = page.locator('[data-entry="Diagram.canvas"] a', { hasText: 'Diagram.canvas' });
  await link.waitFor();
  assert.equal(await link.getAttribute('href'), '/diagrams/?file=Diagram.canvas');
  const packed = page.locator('[data-entry="Pets.canvasx"] a', { hasText: 'Pets.canvasx' });
  assert.equal(await packed.getAttribute('href'), '/diagrams/?file=Pets.canvasx');
  assert.equal(await link.getAttribute('target'), null, 'Diagrams opens in this window, not a tab');
  const paper = page.locator('[data-entry="talk.paperx"] a', { hasText: 'talk.paperx' });
  assert.equal(await paper.getAttribute('href'), '/cloud/office/3');
  await context.close();
});

await check('New diagram makes a packed diagram with a free name and opens it', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 } });
  const page = await context.newPage();
  await cloudRoutes(page);
  const asked: string[] = [];
  await page.route('**/cloud/api/files/content?*', (route) => {
    const url = new URL(route.request().url());
    const path = url.searchParams.get('path')!;
    asked.push(`${route.request().method()} ${path} ${url.searchParams.get('pack')} ${url.searchParams.get('ifNew')}`);
    const taken = path === 'Untitled diagram.canvasx';
    const body = taken ? { code: 'exists', error: 'already there' } : entry(9, path);
    return route.fulfill({ status: taken ? 412 : 201, contentType: 'application/json', body: JSON.stringify(body) });
  });
  await page.goto(`${origin}/cloud/files`);
  await page.locator('[data-new="menu"]').click();
  await page.getByRole('menuitem', { name: 'New diagram' }).click();
  await page.waitForURL(/\/diagrams\/?\?file=Untitled(%20|\+)diagram(%20|\+)2\.canvasx/);
  assert.deepEqual(asked.slice(0, 2), ['PUT Untitled diagram.canvasx 1 1', 'PUT Untitled diagram 2.canvasx 1 1']);
  await context.close();
});

await check("leaving a note gives the window its own name back", async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 } });
  const page = await context.newPage();
  await cloudRoutes(page);
  await page.goto(`${origin}/cloud/notes?vault=Notes&note=a.md`);
  await page.waitForFunction(() => document.title.includes('a · '));
  await page.evaluate(() => {
    window.history.pushState({}, '', '/cloud/files');
    window.dispatchEvent(new PopStateEvent('popstate'));
  });
  await page.locator('[data-entry="Diagram.canvas"]').waitFor();
  assert.equal(await page.title(), 'LosOS Cloud');
  await context.close();
});

const setupState = {
  hostName: 'chill-losos',
  fqdn: 'chill-losos.local',
  address: '192.168.1.20',
  tls: true,
  certificate: {
    url: '/setup/losos-ca.crt',
    fingerprint: `sha256:${'ab'.repeat(32)}`,
    fingerprintDisplay: Array(32).fill('AB').join(':'),
    expires: '2028-12-18T00:00:00Z',
  },
};

async function untrusted(page: Page): Promise<void> {
  // What Chromium answers for a page whose certificate was clicked through.
  await page.addInitScript(() => {
    navigator.serviceWorker.register = () =>
      Promise.reject(new DOMException('Failed to register a ServiceWorker: An SSL certificate error occurred when fetching the script.', 'SecurityError'));
  });
  await shellRoutes(page);
  await page.route('**/setup/state.json', (route) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(setupState) }));
}

await check('a refused certificate offers to trust the box, with the certificate and how to check it', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 } });
  const page = await context.newPage();
  await untrusted(page);
  await page.goto(`${origin}/`);
  const offer = page.locator('[data-testid="install-offer"]');
  await offer.waitFor();
  assert.equal(await offer.getAttribute('data-offer'), 'trust');
  await page.locator('[data-testid="trust-action"]').click();
  const dialog = page.locator('[data-testid="trust-dialog"]');
  await dialog.getByRole('link', { name: 'Get the certificate' }).waitFor();
  assert.match(await dialog.locator('[data-testid="trust-steps"]').innerText(), /fingerprint on the box's own screen/);
  // The page came the same way as the file, so it vouches for nothing.
  assert.doesNotMatch(await dialog.innerText(), /AB:AB:AB/);
  await context.close();
});

await check('dismissing the trust offer is remembered, apart from the install offer', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 } });
  const page = await context.newPage();
  await untrusted(page);
  await page.goto(`${origin}/`);
  await page.locator('[data-offer="trust"]').waitFor();
  await page.locator('[data-testid="install-dismiss"]').click();
  await page.locator('[data-testid="install-offer"]').waitFor({ state: 'detached' });
  await page.reload();
  await page.waitForTimeout(800);
  assert.equal(await page.locator('[data-testid="install-offer"]').count(), 0);
  assert.equal(await page.evaluate(() => window.localStorage.getItem('losos.installOffer.dismissed')), null);
  await context.close();
});

await browser.close();
await closeServer();
finish();
