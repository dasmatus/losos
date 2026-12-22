/* The moving backgrounds under Settings › Look, under the admin CSP: the
 * pixel field (src/components/pixel-field), drawn in the page's own colours,
 * and an uploaded GIF (src/lib/wallpaper.ts). Both stand still under
 * prefers-reduced-motion. */
import { fileURLToPath } from 'bun';
import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { trustedState } from './setup-state.ts';

/* Two frames of 16 by 16, 100 ms each: red, then blue. */
const gif = fileURLToPath(new URL('./fixtures/two-frames.gif', import.meta.url));
const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function look(name: string | null, veil = 60) {
  return {
    version: 1,
    background: name === null ? { kind: 'none' } : { kind: 'shipped', name },
    veil,
    widgets: [],
    shipped: ['tide', 'grid', 'dusk', 'pixels'],
  };
}

async function open(background: string | null, reducedMotion: 'reduce' | 'no-preference' = 'no-preference') {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion });
  const problems: string[] = [];
  page.on('pageerror', (e) => problems.push(String(e)));
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (e) => {
      (window as unknown as { __csp: string[] }).__csp ??= [];
      (window as unknown as { __csp: string[] }).__csp.push(`${e.violatedDirective} ${e.blockedURI}`);
    });
    window.sessionStorage.setItem('losos-token', 'a'.repeat(64));
  });
  await shellRoutes(page);
  await page.route('**/api/look', (route) => route.fulfill({ json: look(background) }));
  await page.goto(`${origin}/`, { waitUntil: 'networkidle' });
  return { page, problems };
}

/** The canvas's colour at its top-left corner, which is always ground. */
const corner = (page: Page) =>
  page.locator('[data-pixel-field] canvas').evaluate((canvas: HTMLCanvasElement) => {
    const data = canvas.getContext('2d')!.getImageData(0, 0, 1, 1).data;
    return [data[0], data[1], data[2]];
  });

/** The canvas's pixels as one string, to tell two frames apart. */
const frame = (page: Page) =>
  page.locator('[data-pixel-field] canvas').evaluate((canvas: HTMLCanvasElement) => canvas.toDataURL());

await check('Pixels draws the moving field behind the shell, with no picture and no CSP violation', async () => {
  const { page, problems } = await open('pixels');
  const field = page.locator('[data-pixel-field]');
  await field.waitFor({ state: 'attached' });
  assert.equal(await field.getAttribute('data-pixel-field'), 'moving');
  assert.equal(await page.evaluate(() => document.documentElement.classList.contains('has-bg')), false);
  const shell = await page.locator('.losos-shell').evaluate((el) => getComputedStyle(el).backgroundColor);
  assert.equal(shell, 'rgba(0, 0, 0, 0)', `the shell hides the field: ${shell}`);
  const first = await frame(page);
  await page.waitForTimeout(400);
  assert.notEqual(await frame(page), first, 'the field did not move');
  const csp = await page.evaluate(() => (window as unknown as { __csp?: string[] }).__csp ?? []);
  assert.deepEqual(csp, []);
  assert.deepEqual(problems, []);
  await page.close();
});

await check('the field follows the theme: a light ground in light, a dark one in dark', async () => {
  const { page } = await open('pixels');
  await page.locator('[data-pixel-field]').waitFor({ state: 'attached' });
  await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
  await page.waitForTimeout(200);
  const dark = await corner(page);
  await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'light'));
  await page.waitForTimeout(200);
  const light = await corner(page);
  assert.ok(dark.every((v) => v! < 40), `dark ground is not dark: ${dark}`);
  assert.ok(light.every((v) => v! > 200), `light ground is not light: ${light}`);
  await page.close();
});

await check('under prefers-reduced-motion the field is one still frame', async () => {
  const { page } = await open('pixels', 'reduce');
  const field = page.locator('[data-pixel-field]');
  await field.waitFor({ state: 'attached' });
  assert.equal(await field.getAttribute('data-pixel-field'), 'still');
  const first = await frame(page);
  await page.waitForTimeout(400);
  assert.equal(await frame(page), first, 'a still field moved');
  await page.close();
});

await check('a plain background draws no field', async () => {
  const { page } = await open(null);
  await page.getByTestId('desktop').waitFor();
  assert.equal(await page.locator('[data-pixel-field]').count(), 0);
  await page.close();
});

await check('the first-run wizard over the field stays inside a laptop window', async () => {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
  await shellRoutes(page);
  const answers: [string, number, object][] = [
    ['**/api/setup/claim', 200, { claimed: false, ready: true, waitingFor: null }],
    ['**/setup/state.json', 200, { ...trustedState(), tls: false, certificate: null }],
    ['**/api/me', 401, { error: 'sign in first' }],
  ];
  for (const [path, status, json] of answers) await page.route(path, (route) => route.fulfill({ status, json }));
  await page.goto(`${origin}/`, { waitUntil: 'networkidle' });
  await page.locator('input[name="new-password"]').waitFor();
  const wide = await page.evaluate(() => document.documentElement.scrollWidth);
  assert.ok(wide <= 1280, `the wizard is ${wide}px wide in a 1280px window`);
  await page.close();
});

/** Settings, Look with a GIF just uploaded, and what the CSP refused. */
async function openGif(reducedMotion: 'reduce' | 'no-preference') {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion });
  const refused: string[] = [];
  page.on('console', (m) => {
    if (m.text().includes('Content Security Policy')) refused.push(m.text());
  });
  let background: Record<string, unknown> = { kind: 'shipped', name: 'pixels' };
  const mine = () => ({ version: 1, background, veil: 20, personal: true, widgets: [], shipped: ['tide', 'pixels'] });
  await page.addInitScript(() => window.sessionStorage.setItem('losos-token', 'a'.repeat(64)));
  await shellRoutes(page);
  await page.route('**/api/state', (route) => route.fulfill({ json: { mode: 'local', sharing: false } }));
  await page.route('**/api/status', (route) => route.fulfill({ json: { state: 'idle', progress: 0, message: '' } }));
  const settings = { hostName: 'mattbox', computeWindowStart: '23:00', computeWindowEnd: '07:00' };
  await page.route('**/api/settings', (route) => route.fulfill({ json: settings }));
  await page.route('**/api/look', (route) => route.fulfill({ json: mine() }));
  await page.route('**/api/look/background**', (route) => {
    if (route.request().method() === 'GET') return route.fulfill({ status: 200, contentType: 'image/gif', path: gif });
    background = { kind: 'upload', version: 1, contentType: 'image/gif', url: '/api/look/background/ada?v=1' };
    return route.fulfill({ json: mine() });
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
  const { page, refused } = await openGif('no-preference');
  assert.equal(await image(page), 'url("/api/look/background/ada?v=1")');
  assert.equal(await page.locator('[data-pixel-field]').count(), 0);
  await swatch(page).waitFor();
  assert.ok((await colours(page)).size > 1, 'the GIF does not play');
  assert.deepEqual(refused, []);
  await page.close();
});

await check('with reduced motion the first frame stands still, behind the page and in the picker', async () => {
  const { page, refused } = await openGif('reduce');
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
  const { page } = await openGif('no-preference');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.waitForFunction(() => document.documentElement.style.getPropertyValue('--losos-bg-image').includes('data:image'));
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.waitForFunction(() => document.documentElement.style.getPropertyValue('--losos-bg-image').includes('/api/look/'));
  await page.close();
});

await browser.close();
close();
finish();
