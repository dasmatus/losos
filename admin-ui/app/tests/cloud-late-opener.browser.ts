/* A file list is often on screen before the box has said which types Office
 * opens. Its rows must lead to Office once that answer is in. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

const entry = (id: number, name: string, mime: string, dir = false) => ({
  id, path: name, name, dir, size: 1, mtime: 1, etag: 'x', mime, favorite: false,
});

await check('a row listed before Office has answered leads to Office afterwards', async () => {
  const page = await browser.newPage({ locale: 'en-US' });
  let answer = (): void => {};
  const asked = new Promise<void>((resolve) => (answer = resolve));
  await page.route('**/cloud/api/**', async (route) => {
    const path = new URL(route.request().url()).pathname.slice('/cloud/api'.length);
    if (path === '/me') return json(route, { login: 'matus', name: 'Matus', email: '', used: 1, free: 9, product: 'LosOS Cloud' });
    if (path === '/files') return json(route, { folder: entry(1, '', '', true), entries: [entry(42, 'Trip plan.docx', 'application/msword')] });
    if (path !== '/office/extensions') return json(route, {});
    await asked;
    return json(route, { extensions: [{ extension: 'docx', edit: true, mode: 'import', importTarget: 'paper' }] });
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  await page.goto(`${origin}/cloud/files`);
  const row = page.locator('[data-entry-id="42"]');
  const link = row.getByRole('link', { name: 'Trip plan.docx' });
  await link.waitFor();
  assert.notEqual(await link.getAttribute('href'), '/cloud/office/42');
  answer();
  await row.locator('a[href="/cloud/office/42"]').waitFor();
  await row.getByRole('checkbox').click();
  await page.locator('[data-selection]').waitFor();
  await page.close();
});

await browser.close();
await closeServer();
finish();
