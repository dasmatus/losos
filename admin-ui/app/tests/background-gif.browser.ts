/* A GIF behind the pages (src/lib/wallpaper.ts): it plays, and a person who
 * asked for less motion gets its first frame instead, in the page and in
 * the picker, under the admin CSP. */
import { fileURLToPath } from 'bun';
import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';

/* Two frames of 16 by 16, 100 ms each: red, then blue. */
const gif = fileURLToPath(new URL('./fixtures/two-frames.gif', import.meta.url));
const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

async function open(reducedMotion: 'reduce' | 'no-preference') {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion });
  const refused: string[] = [];
  page.on('console', (m) => {
    if (m.text().includes('Content Security Policy')) refused.push(m.text());
  });
  let background: Record<string, unknown> = { kind: 'shipped', name: 'pixels' };
  const look = () => ({ version: 1, background, veil: 20, personal: true, widgets: [], shipped: ['tide', 'pixels'] });
  const json = (body: unknown) => ({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
  await page.addInitScript(() => window.sessionStorage.setItem('losos-token', 'a'.repeat(64)));
  await shellRoutes(page);
  await page.route('**/api/state', (route) => route.fulfill(json({ mode: 'local', sharing: false })));
  await page.route('**/api/status', (route) => route.fulfill(json({ state: 'idle', progress: 0, message: '' })));
  await page.route('**/api/settings', (route) =>
    route.fulfill(json({ hostName: 'mattbox', computeWindowStart: '23:00', computeWindowEnd: '07:00' })),
  );
  await page.route('**/api/look', (route) => route.fulfill(json(look())));
  await page.route('**/api/look/background**', (route) => {
    if (route.request().method() === 'GET') return route.fulfill({ status: 200, contentType: 'image/gif', path: gif });
    background = { kind: 'upload', version: 1, contentType: 'image/gif', url: '/api/look/background/ada?v=1' };
    return route.fulfill(json(look()));
  });
  await page.goto(`${origin}/settings/look`, { waitUntil: 'networkidle' });
  await page.getByTestId('background-file').setInputFiles(gif);
  await page.waitForFunction(() => document.documentElement.classList.contains('has-bg'));
  return { page, refused };
}

const image = (page: Page) => page.evaluate(() => document.documentElement.style.getPropertyValue('--losos-bg-image'));
const swatch = (page: Page) => page.getByRole('radio', { name: 'Your own picture or GIF' }).locator('img');

/** The colours a 20 px corner of the window shows over half a second. */
async function colours(page: Page): Promise<Set<string>> {
  const seen = new Set<string>();
  for (let shot = 0; shot < 10; shot += 1) {
    const png = await page.screenshot({ clip: { x: 1255, y: 775, width: 20, height: 20 } });
    seen.add(Bun.hash(png).toString());
    await page.waitForTimeout(60);
  }
  return seen;
}

await check('an uploaded GIF replaces the pixels and plays behind the page', async () => {
  const { page, refused } = await open('no-preference');
  assert.equal(await image(page), 'url("/api/look/background/ada?v=1")');
  assert.equal(await page.locator('[data-pixel-field]').count(), 0);
  await swatch(page).waitFor();
  assert.ok((await colours(page)).size > 1, 'the GIF does not play');
  assert.deepEqual(refused, []);
  await page.close();
});

await check('with reduced motion the first frame stands still, behind the page and in the picker', async () => {
  const { page, refused } = await open('reduce');
  assert.match(await image(page), /^url\("data:image\//);
  await swatch(page).waitFor();
  assert.match((await swatch(page).getAttribute('src')) ?? '', /^data:image\//);
  assert.equal((await colours(page)).size, 1, 'the GIF moves');
  const [red, , blue] = await swatch(page).evaluate((img: HTMLImageElement) => {
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 1;
    const context = canvas.getContext('2d')!;
    context.drawImage(img, 0, 0, 1, 1);
    return [...context.getImageData(0, 0, 1, 1).data];
  });
  assert.ok(red! > 200 && blue! < 60, `not the first frame: ${red} ${blue}`);
  assert.deepEqual(refused, []);
  await page.close();
});

await check('turning reduced motion on or off while the page is open takes effect', async () => {
  const { page } = await open('no-preference');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.waitForFunction(() => document.documentElement.style.getPropertyValue('--losos-bg-image').includes('data:image'));
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.waitForFunction(() => document.documentElement.style.getPropertyValue('--losos-bg-image').includes('/api/look/'));
  await page.close();
});

await browser.close();
close();
finish();
