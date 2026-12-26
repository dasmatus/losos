/* LosOS Office saying no: a format it cannot import is named, and "Back to
 * files" goes to the files in LosOS Cloud. */

import type { Page, Route } from 'playwright';

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function box(lang: string): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/health', (route) => json(route, 200, { ok: true }));
  await page.route('**/api/me', (route) => json(route, 200, {
    name: 'matus', displayName: 'Matus', groups: ['losos-admins', 'losos-owner'], admin: true,
    spareKey: false, sections: ['storage', 'account'], standalone: true,
  }));
  await page.addInitScript((code: string) => {
    window.localStorage.setItem('losos-tour', 'seen');
    window.localStorage.setItem('losos-lang', code);
  }, lang);
  return page;
}

const imports = { en: 'Import to LosOS Office', sk: 'Importovať do LosOS Office', de: 'In LosOS Office übernehmen' };

for (const lang of ['en', 'sk', 'de'] as const) {
  await check(`a format the box cannot import is named in ${lang}, not called a broken file`, async () => {
    const page = await box(lang);
    const file = { id: 42, path: 'Trip.rtf', name: 'Trip.rtf', dir: false, size: 1, mtime: 1, etag: 'e', mime: 'text/rtf', favorite: false };
    await page.route('**/files/by-id/**', (route) => json(route, 200, file));
    await page.route('**/office/open', (route) => json(route, 200, { kind: 'import', fileId: '42', name: 'Trip.rtf', extension: 'rtf', importTarget: 'paper' }));
    await page.route('**/import/prepare', (route) => json(route, 422, { error: 'office file .rtf is not a supported import format', extension: 'rtf' }));
    await page.goto(`${origin}/cloud/office/42`, { waitUntil: 'domcontentloaded' });
    await page.getByRole('button', { name: imports[lang] }).click();
    const text = await page.getByRole('dialog').locator('#office-error-body').innerText();
    assert.ok(/rtf/i.test(text), text);
    await page.context().close();
  });
}

await check('Back to files opens the files in LosOS Cloud', async () => {
  const page = await box('en');
  await page.route('**/office/api/files', (route) => json(route, 500, { error: 'disk' }));
  await page.goto(`${origin}/office`, { waitUntil: 'domcontentloaded' });
  await page.getByRole('dialog').getByRole('button', { name: 'Back to files' }).click();
  await page.waitForURL(`${origin}/cloud/**`);
  await page.context().close();
});

await browser.close();
await closeServer();
finish();
