/* Foldables: a book-style foldable's cover screen is a phone, its inner
 * screen unfolded flat is a tablet with the side panel, and held like a
 * book (two viewport segments side by side) the panel fills the left
 * segment and the page starts on the right one. Sizes are a Galaxy Z Fold
 * class device in CSS pixels at a device scale of 2.5. The fold is the
 * Viewport Segments API, emulated through Chromium's DevTools protocol.
 * Against dist/, like the other browser checks.
 *
 *   bun run build && bun tests/foldable.browser.ts
 *
 * Set FOLD_ARTIFACTS=<dir> to also write a screenshot of each posture. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { box, launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve();
const browser = await launch();
const { check, finish } = runner();
const ARTIFACTS = Bun.env.FOLD_ARTIFACTS;

const COVER = { width: 362, height: 926 };
const INNER = { width: 724, height: 870 };
const PHONE = { width: 390, height: 844 };

async function open(viewport: { width: number; height: number }, fold?: number): Promise<Page> {
  const page = await browser.newPage({ viewport, deviceScaleFactor: ARTIFACTS ? 2.5 : 1, isMobile: true, hasTouch: true });
  if (fold !== undefined) {
    const cdp = await page.context().newCDPSession(page);
    // A vertical hinge with no width: two segments side by side.
    await cdp.send('Emulation.setDeviceMetricsOverride', {
      ...viewport,
      deviceScaleFactor: ARTIFACTS ? 2.5 : 1,
      mobile: true,
      displayFeature: { orientation: 'vertical', offset: fold, maskLength: 0 },
    });
  }
  await shellRoutes(page);
  await page.goto(origin + '/', { waitUntil: 'networkidle' });
  await page.locator('main').first().waitFor();
  return page;
}

const bottomNav = (page: Page) => page.locator('[data-slot="bottom-nav"]');
const panel = (page: Page) => page.locator('nav[data-slot="sidebar"]:not([data-mobile])');

async function shoot(page: Page, name: string): Promise<void> {
  if (ARTIFACTS) await page.screenshot({ path: `${ARTIFACTS}/${name}.png` });
}

await check('a phone keeps the bottom bar', async () => {
  const page = await open(PHONE);
  assert.equal(await bottomNav(page).count(), 1, 'bottom bar on a phone');
  assert.equal(await panel(page).count(), 0, 'no side panel on a phone');
  await page.close();
});

await check('the cover screen is a phone', async () => {
  const page = await open(COVER);
  assert.equal(await bottomNav(page).count(), 1, 'bottom bar on the cover screen');
  assert.equal(await panel(page).count(), 0, 'no side panel on the cover screen');
  await shoot(page, 'cover');
  await page.close();
});

await check('the inner screen unfolded flat keeps the side panel', async () => {
  const page = await open(INNER);
  assert.equal(await bottomNav(page).count(), 0, 'no bottom bar on the inner screen');
  await panel(page).waitFor();
  const nav = await box(panel(page));
  assert.ok(nav.width > 100, `side panel is drawn (${nav.width} px)`);
  await shoot(page, 'inner-flat');
  await page.close();
});

await check('held like a book, the panel fills the left segment and the page the right', async () => {
  const half = INNER.width / 2;
  const page = await open(INNER, half);
  assert.equal(
    await page.evaluate(() => matchMedia('(horizontal-viewport-segments: 2)').matches),
    true,
    'the browser reports two segments',
  );
  assert.equal(await bottomNav(page).count(), 0, 'no bottom bar while spread over the fold');
  const nav = await box(panel(page));
  assert.ok(Math.abs(nav.width - half) <= 1, `panel is the left segment (${nav.width} px, segment ${half} px)`);
  const main = await box(page.locator('main').first());
  assert.ok(main.x >= half - 1, `page starts on the right segment (x ${main.x})`);
  await shoot(page, 'inner-book');
  await page.close();
});

await browser.close();
closeServer();
finish();
