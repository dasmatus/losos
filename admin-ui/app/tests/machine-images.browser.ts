/* The Machines page's images out of LosOS Cloud (machine-cloud-image.tsx,
 * use-image-copies.ts), over backend/src/http/vm_image_copy.rs: picking a
 * file, the word on who can read it, the copy's progress, and its end. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Page, Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Copy {
  name: string;
  size: number;
  sent: number;
  state: string;
  upload_id: string | null;
  error: string | null;
}

class Fixture {
  static copy(more: Partial<Copy> = {}): Copy {
    return { name: 'router', size: 1000, sent: 0, state: 'copying', upload_id: null, error: null, ...more };
  }

  static file(name: string, size: number) {
    return { id: name.length, path: name, name, dir: false, size, mtime: 1_790_000_000, etag: name, mime: 'application/octet-stream' };
  }

  static upload(id: string, name: string) {
    return { id, name, stored: true, size: 1000, min_disk_gib: 8, created_at: 1_790_000_000 };
  }

  static vms(uploads: object[]) {
    const image = { id: 'losos', name: 'LosOS', family: 'losos', cloud_init: false, efi: true, disk_gib: 20, memory_mib: 4096 };
    const shape = { cpu: 1, memory_mib: 2048, disk_gib: 20 };
    return {
      available: true,
      catalogue: { images: [image], installer_only: [], not_offered: [], shape, fee_bps: 5000, max_replicas: 10, max_upload_bytes: 5000, published: true },
      listings: [{ id: 'lst_1', kind: 'vm', unit: 'replica-month', unit_price: 600, currency: 'eur', available: 4 }],
      account: {
        fee_bps: 400, vm_fee_bps: 5000, currency: 'eur', seller_ready: true, can_sell_storage: true, can_sell_compute: false,
        can_host_vms: true, listings: [], purchases: [], sales: [], uploads,
        entitlements: { storage_gib: 0, compute_vcpu_hours: 0, next_expiry: null },
      },
      machines: [],
    };
  }
}

/** The box: what its copy is doing, and what it was asked. */
class Box {
  copy: Copy | null = null;
  uploads: object[] = [];
  refusal: string | null = null;
  readonly asked: [string, unknown][] = [];

  constructor(private readonly cloud = true) {}

  private copies(route: Route) {
    const request = route.request();
    if (request.method() === 'GET') return json(route, 200, { copy: this.copy });
    this.asked.push([request.method(), request.postDataJSON()]);
    if (this.refusal !== null) return json(route, 415, { error: this.refusal });
    this.copy = request.method() === 'POST' ? Fixture.copy() : null;
    return json(route, 202, { copy: this.copy });
  }

  async open(): Promise<{ page: Page; errors: string[] }> {
    const context = await browser.newContext({ viewport: { width: 1280, height: 1400 }, locale: 'en-US' });
    const page = await context.newPage();
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await page.route('**/api/**', (route) => json(route, 200, {}));
    await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
    await page.route('**/api/me', (route) =>
      json(route, 200, { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: true }),
    );
    await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
    await page.route('**/api/settings', (route) => json(route, 200, { hostName: 'kitchen', sharingMyStorage: true }));
    await page.route('**/api/vms', (route) => json(route, 200, Fixture.vms(this.uploads)));
    await page.route('**/api/vms/images/cloud', (route) => this.copies(route));
    await page.route('**/cloud/api/me', (route) => json(route, this.cloud ? 200 : 404, { login: 'eva' }));
    await page.route('**/cloud/api/files?*', (route) =>
      json(route, 200, {
        folder: { path: '' },
        entries: [Fixture.file('router.qcow2', 1000), Fixture.file('huge.qcow2', 9000), Fixture.file('letter.docx', 10)],
      }),
    );
    await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
    await page.goto(`${origin}/machines`);
    await page.getByTestId('machines-start').waitFor();
    return { page, errors };
  }

  /** Pick the router's image beside the System list, up to the dialog. */
  async pick(page: Page) {
    await page.getByTestId('machines-start').getByRole('button', { name: 'From LosOS Cloud' }).click();
    await page.getByRole('dialog').getByText('router.qcow2').click();
    await page.getByRole('dialog').getByRole('button', { name: 'Use this' }).click();
    const dialog = page.getByRole('dialog').filter({ hasText: 'Send this image to the edge?' });
    await dialog.waitFor();
    return dialog;
  }
}

await check('an image picked in LosOS Cloud is sent by the box and then chosen for the machine', async () => {
  const box = new Box();
  const { page, errors } = await box.open();
  const dialog = await box.pick(page);
  const words = await dialog.innerText();
  assert.match(words, /operator can read it, and so can the owner of any box that runs the machine/);
  assert.deepEqual(box.asked, [], 'something was sent before the person agreed');
  await dialog.getByLabel('Name of the image').fill('Router at home');
  await dialog.getByLabel('Boots with UEFI').check();
  await dialog.getByRole('button', { name: 'Send a copy' }).click();
  await dialog.waitFor({ state: 'detached' });
  assert.deepEqual(box.asked, [['POST', { path: 'router.qcow2', name: 'Router at home', efi: true }]]);

  const row = page.getByTestId('machines-start').getByTestId('machines-cloud-copy');
  box.copy = Fixture.copy({ sent: 420 });
  await row.getByText('42%', { exact: false }).waitFor();
  box.uploads = [Fixture.upload('upl_1', 'Router at home')];
  box.copy = Fixture.copy({ sent: 1000, state: 'stored', upload_id: 'upl_1' });
  await row.waitFor({ state: 'detached' });
  await page.locator('[data-toast]').filter({ hasText: 'Image uploaded' }).waitFor();
  const system = page.getByTestId('machines-start').getByLabel('System');
  await system.locator('option', { hasText: 'Router at home' }).waitFor({ state: 'attached' });
  assert.equal(await system.inputValue(), 'upl_1');
  assert.deepEqual(box.asked.at(-1), ['DELETE', null], 'the ended copy was not dismissed');
  assert.deepEqual(errors, []);
  await page.context().close();
});

await check('only disk images the edge takes can be picked', async () => {
  const { page } = await new Box().open();
  await page.getByTestId('machines-images').getByRole('button', { name: 'From LosOS Cloud' }).click();
  const picker = page.getByRole('dialog');
  await picker.getByText('router.qcow2').waitFor();
  for (const name of ['huge.qcow2', 'letter.docx']) {
    await picker.getByText(name).click({ force: true });
    assert.equal(await picker.getByRole('button', { name: 'Use this' }).isDisabled(), true, `${name} could be picked`);
  }
  await page.context().close();
});

await check('a page opened during a copy shows it, and Stop calls it off', async () => {
  const box = new Box();
  box.copy = Fixture.copy({ sent: 100 });
  const { page } = await box.open();
  const row = page.getByTestId('machines-images').getByTestId('machines-cloud-copy');
  await row.getByText('10%', { exact: false }).waitFor();
  await row.getByRole('button', { name: 'Stop' }).click();
  await row.waitFor({ state: 'detached' });
  assert.deepEqual(box.asked, [['DELETE', null]]);
  await Bun.sleep(1500);
  assert.equal(await page.locator('[data-toast]').count(), 0, 'stopping it was told as a failure');
  await page.context().close();
});

await check('a refusal and a copy that failed are told in the box’s own words', async () => {
  const box = new Box();
  const { page } = await box.open();
  box.refusal = 'that file is not a QCOW2 disk image';
  await (await box.pick(page)).getByRole('button', { name: 'Send a copy' }).click();
  await page.locator('[data-toast]').filter({ hasText: 'that file is not a QCOW2 disk image' }).waitFor();
  assert.equal(await page.getByTestId('machines-cloud-copy').count(), 0);
  box.refusal = null;
  await (await box.pick(page)).getByRole('button', { name: 'Send a copy' }).click();
  await page.getByTestId('machines-cloud-copy').waitFor();
  box.copy = Fixture.copy({ state: 'failed', error: 'the disk is over 512 GiB' });
  await page.locator('[data-toast]').filter({ hasText: 'the disk is over 512 GiB' }).waitFor();
  await page.context().close();
});

await check('a box without LosOS Cloud has no button for it', async () => {
  const { page } = await new Box(false).open();
  await page.waitForLoadState('networkidle');
  assert.equal(await page.getByRole('button', { name: 'From LosOS Cloud' }).count(), 0);
  await page.context().close();
});

await browser.close();
await closeServer();
finish();
