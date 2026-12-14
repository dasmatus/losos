/* A letter template in LosOS Office (src/cloud/office/paper/letter.ts):
 * the store's DIN 5008 Form B template, opened from LosOS Cloud.
 *
 * What is checked: the address block sits in the window the template's
 * `letter:` keys name (45 mm down, 20 mm in, 85 mm wide), the info block
 * 125 mm in, the fold and hole marks at 105, 148.5 and 210 mm, and the text
 * of the letter starts below both blocks, so nothing overlaps; and none of
 * it adds a policy violation.
 *
 * LOSOS_STORE_TEMPLATES names the folder of templates (the Nix check's
 * source has no backend/); without it the test reads the repository's. */

import { type Locator, type Page, type Route } from 'playwright';

import assert from './assert.ts';
import { launch, routeWebSocket, runner, serve } from './harness.ts';
import { yroom } from './yroom.ts';

declare global {
  interface Window {
    __violations: string[];
  }
}

const folder = Bun.env.LOSOS_STORE_TEMPLATES ?? `${import.meta.dir}/../../../backend/src/store/templates`;
const source = await Bun.file(`${folder}/din-5008-form-b.tmplt`).text();

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function json(route: Route, body: unknown) {
  return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
}

/** Opens the template as file 77 of a one-person LosOS Cloud, from `room`. */
async function open(room: ReturnType<typeof yroom>): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US', colorScheme: 'light' });
  const name = 'Business letter, DIN 5008 Form B.tmplt';
  const file = { id: 77, path: name, name, dir: false, size: 1, mtime: 1, etag: 'x', mime: 'text/vnd.losos.tmplt', favorite: false };
  await context.route('**/cloud/api/**', async (route) => {
    const p = new URL(route.request().url()).pathname.slice('/cloud/api'.length);
    if (p === '/me') return json(route, { login: 'matus', name: 'Matus', email: '', used: 1, free: 9e9, product: 'LosOS Cloud' });
    if (p === '/files/by-id/77') return json(route, file);
    if (p === '/collab/doc') {
      return json(route, { name, owner: 'matus', box: 'mattbox.local', perm: 'edit', remote: false, me: { name: 'Matus', address: 'matus@mattbox.local' } });
    }
    return json(route, {});
  });
  await routeWebSocket(context as unknown as Page, /\/cloud\/api\/collab\/ws/, (ws) => room.connect(ws, 'matus'));
  await context.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  const page = await context.newPage();
  await page.goto(`${origin}/cloud/office/77`);
  await page.locator('[data-testid=paper-editor][data-ready]').waitFor();
  await page.locator('.paper-page.paper-letter .letter-address').waitFor();
  return page;
}

/** The box of `el` in millimetres from the sheet's top left corner. */
async function millimetres(page: Page, el: Locator): Promise<{ top: number; left: number; bottom: number; width: number }> {
  const sheet = await page.getByTestId('paper-page').boundingBox();
  const b = await el.boundingBox();
  assert.ok(sheet !== null && b !== null, 'both are drawn');
  const mm = sheet.width / 210;
  return { top: (b.y - sheet.y) / mm, left: (b.x - sheet.x) / mm, bottom: (b.y + b.height - sheet.y) / mm, width: b.width / mm };
}

function near(got: number, want: number, what: string) {
  assert.ok(Math.abs(got - want) < 1, `${what}: ${got.toFixed(1)} mm, want ${want} mm`);
}

const room = yroom(source);
const page = await open(room);

await check('the address block is in the window, 45 mm down and 20 mm in', async () => {
  const a = await millimetres(page, page.locator('.letter-address'));
  near(a.top, 45, 'address top');
  near(a.left, 20, 'address left');
  near(a.width, 85, 'address width');
});

await check('the info block stands 50 mm down and 125 mm in', async () => {
  const i = await millimetres(page, page.locator('.letter-info'));
  near(i.top, 50, 'info top');
  near(i.left, 125, 'info left');
});

await check('fold and hole marks sit at 105, 148.5 and 210 mm', async () => {
  const tops: number[] = [];
  for (const mark of await page.locator('.paper-letter-mark').all()) tops.push((await millimetres(page, mark)).top);
  assert.deepEqual(tops.map((t) => Math.round(t * 2) / 2).sort((a, b) => a - b), [105, 148.5, 210]);
});

await check('the letter text starts below the address and the info block', async () => {
  const a = await millimetres(page, page.locator('.letter-address'));
  const i = await millimetres(page, page.locator('.letter-info'));
  const first = page.locator('.paper-text > :not(.letter-part):visible').first();
  const t = await millimetres(page, first);
  assert.ok(t.top >= a.bottom && t.top >= i.bottom, `text at ${t.top.toFixed(1)} mm, address ends ${a.bottom.toFixed(1)}, info ${i.bottom.toFixed(1)}`);
});

await check('no policy violation', async () => {
  assert.deepEqual(await page.evaluate(() => window.__violations), []);
});

await page.context().close();
room.close();
await browser.close();
await closeServer();
finish();
