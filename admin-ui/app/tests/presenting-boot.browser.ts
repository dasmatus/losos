/* A page opened while another one shares the screen (src/lib/capture-lock.ts),
 * and the switch in a browser that refuses storage (src/lib/presenting.ts).
 *
 * Every value <html data-presenting> takes is written down from before the
 * page's first script, so a moment without it shows. */

import type { BrowserContext, Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { toursSeen } from './tours-seen';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

interface Seen {
  seen: string[];
}

async function box(): Promise<BrowserContext> {
  const context = await browser.newContext({ locale: 'en-US' });
  await toursSeen(context);
  await context.addInitScript(() => {
    const seen: string[] = [];
    Object.assign(window, { seen });
    const note = () => seen.push(document.documentElement?.dataset['presenting'] ?? '');
    new MutationObserver(note).observe(document, { subtree: true, attributes: true, attributeFilter: ['data-presenting'] });
  });
  return context;
}

async function open(context: BrowserContext): Promise<Page> {
  const page = await context.newPage();
  await shellRoutes(page);
  await page.goto(`${origin}/`, { waitUntil: 'domcontentloaded' });
  return page;
}
const presenting = (page: Page) => page.evaluate(() => document.documentElement.dataset['presenting'] ?? '');
const history = (page: Page) => page.evaluate(() => (window as unknown as Seen).seen);

await check('with nobody sharing, the page is masked only until it knows', async () => {
  const context = await box();
  const page = await open(context);
  await page.getByTestId('notification-bell').waitFor();
  assert.deepEqual(await history(page), ['asking', '']);
  assert.equal(await page.getByTestId('presenting-mark').count(), 0);
  await context.close();
});

await check('a page opened during a share is masked from its first script on', async () => {
  const context = await box();
  const sharing = await open(context);
  // Shares, and stays silent: no beat reaches the new page.
  await sharing.evaluate(() => void navigator.locks.request('losos-capture', { mode: 'shared' }, () => new Promise(() => undefined)));
  const page = await open(context);
  await page.getByTestId('presenting-mark').waitFor();
  const seen = await history(page);
  assert.equal(seen[0], 'asking');
  assert.ok(seen.includes('capture'), seen.join());
  assert.ok(!seen.includes(''), `unmasked in between: ${seen.join()}`);
  await context.close();
});

await check('the switch holds without storage, and turns off again', async () => {
  const context = await box();
  await context.addInitScript(() => {
    for (const name of ['getItem', 'setItem', 'removeItem'] as const) {
      const real = Storage.prototype[name] as (...args: string[]) => string | null;
      Object.defineProperty(Storage.prototype, name, {
        value(this: Storage, ...args: string[]) {
          if (args[0] === 'losos-presenting') throw new DOMException('refused', 'SecurityError');
          return real.apply(this, args);
        },
      });
    }
  });
  const page = await open(context);
  await page.getByTestId('notification-bell').waitFor();
  await page.keyboard.press('Alt+Shift+KeyH');
  assert.equal(await presenting(page), 'manual');
  // Past the next look at every source.
  await page.waitForTimeout(2000);
  assert.equal(await presenting(page), 'manual');
  await page.keyboard.press('Alt+Shift+KeyH');
  assert.equal(await presenting(page), '');
  await context.close();
});

await browser.close();
await close();
finish();
