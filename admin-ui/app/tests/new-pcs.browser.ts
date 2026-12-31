/* The edge gateway's New PCs page (src/manage/new-pcs.tsx): the switch, what
 * each PC does, and that a PC whose disks hold data is erased only after the
 * dialog. The routes are stubbed; the gateway's own half is tested in
 * edge/registrar/tests/manage/netboot.rs and nix/tests/netboot.nix. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

enum Known {
  Key = 'abababababababababababababababababababababababababababababababab',
  Old = '52:54:00:00:00:01',
  Fresh = '52:54:00:00:00:02',
}

const pc = (mac: string, over: object) => ({ mac, model: 'QEMU PC', askedAt: 1, state: 'waiting', used: false, from: null, ...over });

async function open(answer: Record<string, any>) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  const writes: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.route('**/manage/api/**', (route: Route) => {
    const request = route.request();
    const { pathname } = new URL(request.url());
    if (request.method() !== 'GET') {
      writes.push(`${request.method()} ${decodeURIComponent(pathname)} ${request.postData() ?? ''}`.trim());
      if (pathname.endsWith('/netboot')) answer.open = request.postDataJSON().open;
      else answer.pcs[0].state = 'accepted';
    }
    return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(answer) });
  });
  await page.addInitScript((key) => sessionStorage.setItem('losos-token', key), Known.Key);
  await page.goto(`${origin}/manage/new-pcs`);
  return { page, context, errors, writes };
}

const row = (page: Page, mac: string) => page.locator(`[data-pc="${mac}"]`);

await check('the switch is off at first and says what it does', async () => {
  const { page, context, errors, writes } = await open({ available: true, open: false, boxes: [], pcs: [] });
  const toggle = page.getByRole('switch', { name: 'Install LosOS on new PCs' });
  await toggle.waitFor();
  assert.match((await toggle.getAttribute('aria-describedby')) ?? '', /description/);
  assert.equal(await page.getByText('No box has answered yet').count(), 0);
  await page.getByText('Install LosOS on new PCs').click();
  await page.getByText('No box has answered yet').waitFor();
  await page.getByText('No PC has started from the network yet').waitFor();
  assert.deepEqual(writes, ['POST /manage/api/netboot {"open":true}']);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a PC with data on its disks is erased only after the dialog', async () => {
  const { page, context, errors, writes } = await open({
    available: true,
    open: true,
    boxes: [
      { name: 'attic', state: 'ready' },
      { name: 'cellar', state: 'ready' },
      { name: 'shed', state: 'preparing' },
    ],
    pcs: [pc(Known.Old, { used: true }), pc(Known.Fresh, { state: 'done', from: 'attic' })],
  });
  await row(page, Known.Fresh).getByText('Installing with the settings of attic').waitFor();
  assert.equal(await row(page, Known.Fresh).getByRole('button', { name: 'Accept' }).count(), 0);
  await row(page, Known.Old).getByText('Its disks hold data').waitFor();
  await row(page, Known.Old).getByRole('button', { name: 'Accept' }).click();
  assert.deepEqual(writes, []);
  const dialog = page.getByRole('dialog');
  await dialog.getByText('Everything on the disks of this PC is lost.').waitFor();
  assert.deepEqual(await dialog.locator('option').allTextContents(), ['attic', 'cellar']);
  await dialog.getByLabel('Take the settings of').selectOption('cellar');
  await dialog.getByRole('button', { name: 'Erase and install' }).click();
  await row(page, Known.Old).getByText('Accepted').waitFor();
  assert.deepEqual(writes, [`POST /manage/api/netboot/pcs/${Known.Old} {"from":"cellar"}`]);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('an edge that installs no PCs says so', async () => {
  const { page, context } = await open({ available: false, open: false, boxes: [], pcs: [] });
  await page.getByText('This edge gateway does not install PCs').waitFor();
  assert.equal(await page.getByRole('switch').count(), 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
