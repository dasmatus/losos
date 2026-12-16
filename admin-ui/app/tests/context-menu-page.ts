/* The page the right-click checks (context-menu.browser.ts) open: the
 * real dist/ bundle under the appliance CSP, the API stubbed, and the
 * menu's locators. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, serve } from './harness.ts';

declare global {
  interface Window {
    __violations: string[];
    __lastMenu: { prevented: boolean };
    __firstMenu: Promise<{ starting: boolean; opacity: string }>;
  }
}

const TOKEN = 'a'.repeat(64);
const served = await serve({ csp: true });
const { origin } = served;
export const closeServer = served.close;
export const browser = await launch();

const json = (route: import('playwright').Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface OpenOptions {
  path?: string;
  viewport?: { width: number; height: number };
  touch?: boolean;
}

export async function open({ path = '/', viewport = { width: 1280, height: 900 }, touch = false }: OpenOptions = {}) {
  const context = await browser.newContext({ viewport, locale: 'en-US', hasTouch: touch, isMobile: touch });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(e.violatedDirective));
    // What the page did with the last right click, read after every handler.
    window.addEventListener('contextmenu', (e) => {
      window.__lastMenu = { prevented: e.defaultPrevented };
    });
  });
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/pins', (route) => json(route, 200, { pins: [], limit: 24 }));
  // One recent file on the Overview, a link the menu can pin.
  await page.route('**/cloud/api/files/recent', (route) =>
    json(route, 200, { entries: [{ id: 7, path: 'Plans.md', name: 'Plans.md', dir: false, size: 10, mtime: 1765800000, etag: 'a', mime: 'text/markdown', favorite: false }] }),
  );
  await page.route('**/nextcloud/status.php', (route) => json(route, 200, { installed: true }));
  await page.route('**/forgejo/', (route) => route.fulfill({ status: 200, contentType: 'text/html', body: '' }));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), TOKEN);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  const atLoad = await page.evaluate(() => window.__violations);
  assert.deepEqual(atLoad, [], `CSP violations at load: ${JSON.stringify(atLoad)}`);
  const done = async () => {
    const violations = (await page.evaluate(() => window.__violations)).slice(atLoad.length);
    assert.deepEqual(violations, [], `the menu added CSP violations: ${JSON.stringify(violations)}`);
    assert.deepEqual(errors, [], 'uncaught errors');
    await context.close();
  };
  return { page, done };
}

export const menu = (page: Page) => page.locator('[data-slot="context-menu"]').first();
export const items = (page: Page) => menu(page).locator('[role^="menuitem"]');
export const texts = async (page: Page): Promise<string[]> => (await items(page).allInnerTexts()).map((s) => s.replace(/\s+/g, ' ').trim());

