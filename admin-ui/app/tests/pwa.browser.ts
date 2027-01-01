/* The web app as a PWA: the manifest under the admin CSP, the service
 * worker's precached shell loading offline, the install offer, the offline
 * banner, and offline mode for someone who was signed in. */

import assert from './assert.ts';
import type { BrowserContext, Page } from 'playwright';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

interface Opened {
  context: BrowserContext;
  page: Page;
  errors: string[];
  violations: string[];
}

async function open(options: { locale?: string; path?: string } = {}): Promise<Opened> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: options.locale ?? 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  const violations: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => {
    if (/Content Security Policy/i.test(m.text())) violations.push(m.text());
  });
  await shellRoutes(page);
  await page.goto(`${origin}${options.path ?? '/'}`, { waitUntil: 'networkidle' }); // A check that goes offline would lose the late chunks.
  return { context, page, errors, violations };
}

async function swReady(page: Page): Promise<void> {
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
    if (navigator.serviceWorker.controller === null) {
      await new Promise<void>((resolve) => navigator.serviceWorker.addEventListener('controllerchange', () => resolve(), { once: true }));
    }
  });
}

await check('the manifest is linked, served as application/manifest+json, and allowed by the CSP', async () => {
  const { context, page, violations } = await open();
  const href = await page.getAttribute('link[rel="manifest"]', 'href');
  assert.equal(href, '/manifest.webmanifest');
  const res = await page.request.get(`${origin}/manifest.webmanifest`);
  assert.equal(res.status(), 200);
  assert.equal(res.headers()['content-type'], 'application/manifest+json');
  const manifest = (await res.json()) as { display: string; start_url: string; scope: string; icons: { sizes: string }[] };
  assert.equal(manifest.display, 'standalone');
  assert.equal(manifest.start_url, '/');
  assert.equal(manifest.scope, '/');
  assert.ok(manifest.icons.some((i) => i.sizes === '192x192') && manifest.icons.some((i) => i.sizes === '512x512'));
  const csp = (await page.request.get(`${origin}/`)).headers()['content-security-policy'] ?? '';
  assert.match(csp, /manifest-src 'self'/);
  await page.waitForTimeout(500);
  assert.deepEqual(violations, []);
  await context.close();
});

await check('the service worker precaches the shell, and the shell loads offline', async () => {
  const { context, page } = await open();
  await swReady(page);
  const cached = await page.evaluate(async () => {
    const names = await caches.keys();
    const shell = names.find((n) => n.startsWith('losos-shell-'));
    if (shell === undefined) return null;
    const keys = await (await caches.open(shell)).keys();
    return { shell, urls: keys.map((k) => new URL(k.url).pathname) };
  });
  assert.ok(cached !== null, 'a losos-shell-<version> cache exists');
  assert.ok(cached.urls.includes('/index.html'), 'the admin shell is precached');
  assert.ok(cached.urls.includes('/cloud/index.html'), 'the Cloud shell is precached');
  assert.ok(cached.urls.includes('/offline.html'), 'the offline page is precached');
  assert.ok(cached.urls.some((u) => u.startsWith('/assets/') && u.endsWith('.js')), 'shell bundles are precached');
  assert.ok(!cached.urls.some((u) => u.startsWith('/api/')), 'no API answer is cached');

  await context.setOffline(true);
  const response = await page.reload();
  assert.ok(response !== null && response.ok(), 'the reload offline got the shell');
  await page.locator('[data-testid="desktop"]').waitFor();
  await context.close();
});

await check('the lazy chunk of the open page is kept, and that page draws offline', async () => {
  const { context, page } = await open();
  await page.locator('[data-testid="desktop"]').waitFor();
  await swReady(page);
  let kept = false;
  // Home needs the chunks it shares, and the worker keeps them one by one.
  for (let i = 0; i < 80 && !kept; i++) {
    kept = await page.evaluate(async () => {
      const loaded = performance.getEntriesByType('resource').map((entry) => new URL(entry.name).pathname);
      const chunks = loaded.filter((path) => /^\/assets\/.+\.(js|css)$/.test(path));
      const found = await Promise.all(chunks.map((path) => caches.match(path)));
      return chunks.some((path) => /\/Home-[^/]+\.js$/.test(path)) && found.every((hit) => hit !== undefined);
    });
    if (!kept) await page.waitForTimeout(250);
  }
  assert.ok(kept, 'the Home chunk and what it needs are kept in the shell cache');
  await context.setOffline(true);
  await page.reload();
  await page.locator('[data-testid="offline-banner"]').waitFor();
  await page.getByText('Your board', { exact: false }).first().waitFor();
  await context.close();
});

await check('offline mode: someone signed in before gets the shell, not the sign-in dialog, and the offline banner', async () => {
  const { context, page } = await open();
  await page.locator('[data-testid="desktop"]').waitFor();
  const marker = await page.evaluate(() => window.localStorage.getItem('losos.offline.who'));
  assert.ok(marker !== null && marker.includes('"user":"matus"'), `remembered: ${marker}`);
  assert.ok(marker !== null && !/token|password|secret/i.test(marker), 'the marker holds no secret');
  await swReady(page);
  await context.setOffline(true);
  await page.reload();
  await page.locator('[data-testid="offline-banner"]').waitFor();
  assert.equal(await page.locator('[role="dialog"]').count(), 0, 'no sign-in dialog in offline mode');
  await context.setOffline(false);
  await page.locator('[data-testid="offline-banner"]').waitFor({ state: 'detached' });
  await context.close();
});

await check('offline without anyone remembered asks for a sign-in and names nobody', async () => {
  const { context, page } = await open();
  await page.evaluate(() => window.localStorage.removeItem('losos.offline.who'));
  await page.unroute('**/api/me');
  await context.setOffline(true);
  await page.reload().catch(() => undefined);
  await page.locator('dialog[open]').waitFor();
  assert.equal(await page.getByText('Matus').count(), 0);
  await context.close();
});

await check('sign-out forgets the remembered person', async () => {
  const { context, page } = await open();
  await page.locator('[data-testid="desktop"]').waitFor();
  await page.locator('[data-testid="signed-in-as"]').click();
  // Sign out leaves for LosOS Login's /auth/logout, another document on the
  // box. Hold it here, so the check reads this origin's storage.
  await context.route('**/auth/logout**', (route) => route.fulfill({ status: 200, contentType: 'text/html', body: '<p>signed out</p>' }));
  await page.locator('[data-testid="sign-out"]').click();
  await page.waitForTimeout(800);
  const marker = await page.evaluate(() => window.localStorage.getItem('losos.offline.who'));
  assert.equal(marker, null);
  await context.close();
});

async function fireInstallPrompt(page: Page): Promise<void> {
  await page.evaluate(() => {
    const event = new Event('beforeinstallprompt') as Event & { prompt: () => Promise<void>; userChoice: Promise<{ outcome: string }> };
    (window as unknown as { __prompted: boolean }).__prompted = false;
    event.prompt = async () => {
      (window as unknown as { __prompted: boolean }).__prompted = true;
    };
    event.userChoice = Promise.resolve({ outcome: 'accepted' });
    window.dispatchEvent(event);
  });
}

await check('the install offer appears on beforeinstallprompt, installs, and stays dismissed', async () => {
  const { context, page } = await open();
  await page.locator('[data-testid="desktop"]').waitFor();
  assert.equal(await page.locator('[data-testid="install-offer"]').count(), 0, 'nothing offered before the event');
  await fireInstallPrompt(page);
  const offer = page.locator('[data-testid="install-offer"]');
  await offer.waitFor();
  assert.equal(await offer.getAttribute('data-offer'), 'prompt');
  await page.locator('[data-testid="install-action"]').click();
  assert.equal(await page.evaluate(() => (window as unknown as { __prompted: boolean }).__prompted), true);
  await offer.waitFor({ state: 'detached' });
  await context.close();
});

await check('dismissing the install offer is remembered across reloads', async () => {
  const { context, page } = await open();
  await page.locator('[data-testid="desktop"]').waitFor();
  await fireInstallPrompt(page);
  await page.locator('[data-testid="install-offer"]').waitFor();
  await page.locator('[data-testid="install-dismiss"]').click();
  await page.locator('[data-testid="install-offer"]').waitFor({ state: 'detached' });
  await page.reload();
  await page.locator('[data-testid="desktop"]').waitFor();
  await fireInstallPrompt(page);
  await page.waitForTimeout(300);
  assert.equal(await page.locator('[data-testid="install-offer"]').count(), 0);
  await context.close();
});

await check('iOS gets the Add to Home Screen instructions, without an Install button', async () => {
  const context = await browser.newContext({
    viewport: { width: 390, height: 844 },
    userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1',
  });
  const page = await context.newPage();
  await shellRoutes(page);
  await page.goto(`${origin}/`);
  const offer = page.locator('[data-testid="install-offer"]');
  await offer.waitFor();
  assert.equal(await offer.getAttribute('data-offer'), 'ios');
  assert.equal(await page.locator('[data-testid="install-action"]').count(), 0);
  await context.close();
});

await check('the banners read in Slovak and German', async () => {
  for (const [locale, offline, install] of [
    ['sk-SK', 'Toto zariadenie nie je dostupné', 'Nainštalovať LosOS'],
    ['de-DE', 'Diese Box ist nicht erreichbar', 'LosOS installieren'],
  ] as const) {
    const { context, page } = await open({ locale });
    await page.locator('[data-testid="desktop"]').waitFor();
    await fireInstallPrompt(page);
    await page.getByText(install, { exact: true }).waitFor();
    await context.setOffline(true);
    await page.getByText(offline, { exact: false }).first().waitFor();
    await context.close();
  }
});

await browser.close();
await closeServer();
finish();
