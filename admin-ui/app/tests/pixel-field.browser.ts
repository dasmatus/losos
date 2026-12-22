/* The moving pixel field (src/components/pixel-field): the Pixels
 * background under Settings › Look, drawn on a canvas under the admin CSP,
 * in the page's own colours, and still under prefers-reduced-motion. */
import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { trustedState } from './setup-state.ts';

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
  await page.route('**/api/look', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(look(background)) }),
  );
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

await browser.close();
close();
finish();
