/* What the LosOS Diagrams checks share (diagrams*.browser.ts): the real
 * dist/ bundle and the real core (src/lab/core-pkg) under the admin CSP,
 * a page that fails on a CSP violation or an uncaught error, a few ways to
 * reach the canvas, and LosOS Cloud as a fake in memory behind /cloud/api,
 * as backend/src/cloud/api.rs answers. */

import type { Browser, Page, Route } from 'playwright';
import assert from './assert.ts';
import { shellRoutes } from './harness.ts';

/* Page globals the checks read back out of the browser. */
declare global {
  interface Window {
    __violations: string[];
  }
}

export enum Login {
  Token = 'cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc',
}

export function json(route: Route, status: number, body: unknown, headers: Record<string, string> = {}) {
  return route.fulfill({ status, contentType: 'application/json', headers, body: JSON.stringify(body) });
}

export interface Opening {
  viewport?: { width: number; height: number };
  locale?: string;
  scheme?: 'light' | 'dark';
  /** A touchscreen, whose browser enlarges pages for two fingers. */
  touch?: boolean;
  routes?: ((page: Page) => Promise<void>) | null;
  query?: string;
  /** What the page shows first: the canvas, or what stands in its place. */
  first?: 'diagram' | 'unopened';
}

export async function openDiagrams(browser: Browser, origin: string, o: Opening = {}) {
  const page = await browser.newPage({ viewport: o.viewport ?? { width: 1440, height: 900 }, locale: o.locale ?? 'en-US', colorScheme: o.scheme ?? 'light', acceptDownloads: true, hasTouch: o.touch ?? false, isMobile: o.touch ?? false });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), Login.Token);
  await shellRoutes(page);
  await page.route('**/api/settings', (route) => json(route, 200, { hostName: 'mattbox', sharingMyStorage: false, cluster: { enable: false } }));
  await page.route('**/api/edge', (route) => json(route, 200, { path: 'none', edges: [] }));
  await page.route('**/api/vms', (route) => json(route, 200, { available: false, reason: 'notSharing' }));
  // No LosOS Cloud unless a check stands one up.
  await page.route('**/cloud/api/**', (route) => json(route, 401, { error: 'signIn', code: 'signIn' }));
  if (o.routes) await o.routes(page);
  await page.goto(`${origin}/diagrams${o.query ? `?${o.query}` : ''}`);
  await page.getByTestId(o.first ?? 'diagram').waitFor({ timeout: 15000 });
  /* Sonner's refused copy of its own stylesheet is logged at load, as on
   * every admin page (tests/app.browser.ts). Nothing after that may add one. */
  const atLoad = await page.evaluate(() => window.__violations);
  assert.ok(atLoad.length <= 2 && atLoad.every((v) => v === 'style-src-elem inline'), `CSP violations at load: ${atLoad.join(', ')}`);
  const clean = async () => {
    const violations = (await page.evaluate(() => window.__violations)).slice(atLoad.length);
    assert.deepStrictEqual(violations, [], `CSP violations: ${violations.join(', ')}`);
    assert.deepStrictEqual(errors, [], `page errors: ${errors.join(' | ')}`);
    await page.close();
  };
  return { page, clean };
}

export function nodes(page: Page) {
  return page.locator('[data-testid=diagram] [data-node]');
}

export function edges(page: Page) {
  return page.locator('[data-testid=diagram] [data-edge]');
}

export function card(page: Page, label: string) {
  return page.locator(`[data-testid=diagram] [data-node][aria-label="${label}"]`);
}

/** A point on the canvas, from its top-left corner. */
export async function at(page: Page, x: number, y: number) {
  const box = (await page.getByTestId('diagram-wrap').boundingBox())!;
  return { x: box.x + x, y: box.y + y };
}

/** The middle of a card on the screen. */
export async function middle(page: Page, label: string) {
  const b = (await card(page, label).boundingBox())!;
  return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
}

export async function fresh(page: Page) {
  await page.getByTestId('file-menu').click();
  await page.getByTestId('file-new').click();
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=diagram] [data-node]').length === 0);
}

/** Arms a tool, clicks the canvas, types the card's words. */
export async function place(page: Page, tool: string, x: number, y: number, words?: string) {
  await page.getByTestId(tool).click();
  const p = await at(page, x, y);
  await page.mouse.click(p.x, p.y);
  if (words !== undefined) {
    await page.getByRole('textbox', { name: 'Card text, in Markdown' }).fill(words);
    await page.keyboard.press('Escape');
  }
}

export async function drag(page: Page, from: { x: number; y: number }, to: { x: number; y: number }, hold?: () => Promise<void>) {
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move((from.x + to.x) / 2, (from.y + to.y) / 2, { steps: 4 });
  await page.mouse.move(to.x, to.y, { steps: 4 });
  if (hold) await hold();
  await page.mouse.up();
}

export async function download(page: Page, testid: string) {
  await page.getByTestId('file-menu').click();
  const [d] = await Promise.all([page.waitForEvent('download'), page.getByTestId(testid).click()]);
  return { name: d.suggestedFilename(), path: await d.path() };
}

/** An Obsidian Canvas file with keys this page does not know. */
export function obsidian() {
  return {
  nodes: [
    { id: 'a1', type: 'text', text: '## Inbox\nsort on Monday', x: -200, y: -80, width: 260, height: 120, color: '4', styleAttributes: { shape: 'pill', border: 'dashed' }, 'x-plugin-pin': true },
    { id: 'b2', type: 'link', url: 'https://obsidian.md', x: 160, y: -80, width: 300, height: 120 },
    { id: 'g0', type: 'group', label: 'This week', x: -240, y: -140, width: 760, height: 260, color: '#2a9d8f' },
  ],
  edges: [{ id: 'e1', fromNode: 'a1', fromSide: 'right', toNode: 'b2', toSide: 'left', toEnd: 'arrow', label: 'read', styleAttributes: { path: 'dotted' }, 'x-plugin-weight': 3 }],
  'x-plugin-doc': { version: 2 },
  };
}

/* A .canvas as the checks read it back, every key it came with kept. */
export type CanvasDoc = {
  nodes: { id?: string; text?: string; color?: string; styleAttributes?: unknown; [key: string]: unknown }[];
  edges: { id?: string; label?: string; [key: string]: unknown }[];
  'x-plugin-doc': { version: number };
  [key: string]: unknown;
};
