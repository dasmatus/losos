/* The person card at the foot of the sidebar (components/person-menu.tsx,
 * person-card-backdrop.tsx, shell-person-menu.tsx).
 *
 * What is checked: without a banner the card shows the wash of the
 * person's colour and no arrow; with one, the banner loads behind the card,
 * blurred; the whole card opens the person menu; and none of it adds a
 * Content-Security-Policy violation or a page error.
 *
 * The real dist/ bundle under the real policy, /api/ stubbed by
 * shellRoutes() with the person's banner added to GET /api/me. */

import assert from './assert.ts';
import { launch, runner, serve, shellRoutes, SHELL_ME, stash } from './harness.ts';
import type { Page } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

/* A banner the page can load: a PNG drawn in the browser itself, three
 * times wider than tall, red on the left and blue on the right. */
async function bannerFile(page: Page): Promise<string> {
  const base64 = await page.evaluate(async () => {
    const canvas = new OffscreenCanvas(1500, 500);
    const ctx = canvas.getContext('2d')!;
    ctx.fillStyle = '#c81e1e';
    ctx.fillRect(0, 0, 750, 500);
    ctx.fillStyle = '#1e1ec8';
    ctx.fillRect(750, 0, 750, 500);
    const bytes = new Uint8Array(await (await canvas.convertToBlob({ type: 'image/png' })).arrayBuffer());
    let s = '';
    for (const b of bytes) s += String.fromCharCode(b);
    return btoa(s);
  });
  return stash('banner.png', Uint8Array.fromBase64(base64));
}

async function open(banner: string | null) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  const errors: string[] = [];
  const violations: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => {
    if (m.type() === 'error' && /Content Security Policy/.test(m.text())) violations.push(m.text());
  });
  await shellRoutes(page, { ...SHELL_ME, accent: 'violet', banner } as typeof SHELL_ME);
  await page.goto(`${origin}/apps`);
  await page.getByTestId('signed-in-as').waitFor();
  return { page, context, errors, violations };
}

await check('without a banner the card is the wash of their colour, with no arrow', async () => {
  const { page, context, errors, violations } = await open(null);
  const card = page.getByTestId('signed-in-as');
  await card.locator('[data-slot=person-card-backdrop][data-accent=violet]').waitFor();
  assert.equal(await card.getByTestId('person-card-banner').count(), 0);
  assert.equal(await card.locator('svg').count(), 0, 'the card still draws an arrow');
  assert.deepEqual([...errors, ...violations], []);
  await context.close();
});

await check('the banner is blurred behind the card, and the whole card opens the menu', async () => {
  const { page, context, errors, violations } = await open('/api/profiles/matus/banner?v=3');
  await page.route('**/api/profiles/matus/banner?v=3', async (route) =>
    route.fulfill({ status: 200, contentType: 'image/png', path: await bannerFile(page) }),
  );
  await page.reload();
  const card = page.getByTestId('signed-in-as');
  const banner = card.getByTestId('person-card-banner');
  await banner.waitFor();
  assert.ok(await banner.evaluate((img: HTMLImageElement) => img.decode().then(() => img.naturalWidth > 0)));
  assert.match(await banner.evaluate((img) => getComputedStyle(img).filter), /blur/);

  const name = (await card.getByTestId('signed-in-name').boundingBox())!;
  await page.mouse.click(name.x + name.width / 2, name.y + name.height / 2);
  await page.locator('[data-slot=person-menu]').waitFor();
  assert.deepEqual([...errors, ...violations], []);
  await context.close();
});

await browser.close();
closeServer();
finish();
