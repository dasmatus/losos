/* The box behind machine-images.browser.ts: its images, LosOS Cloud's files
 * and the one copy, answered without a server. */

import type { Browser, Page, Route } from 'playwright';

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

export interface Copy {
  id: string;
  name: string;
  size: number;
  sent: number;
  state: string;
  upload_id: string | null;
  error: string | null;
}

export class Fixture {
  static copy(more: Partial<Copy> = {}): Copy {
    return { id: 'cp_1', name: 'router', size: 1000, sent: 0, state: 'copying', upload_id: null, error: null, ...more };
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
export class Box {
  #copy: Copy | null = null;
  get copy() { return this.#copy; }
  set copy(value: Copy | null) { this.#copy = value; }
  #uploads: object[] = [];
  get uploads() { return this.#uploads; }
  set uploads(value: object[]) { this.#uploads = value; }
  #refusal: string | null = null;
  get refusal() { return this.#refusal; }
  set refusal(value: string | null) { this.#refusal = value; }
  /** Holds a write's answer back. */
  #slow: Promise<void> | null = null;
  get slow() { return this.#slow; }
  set slow(value: Promise<void> | null) { this.#slow = value; }
  /** Whether the person may only look. */
  #viewer = false;
  get viewer() { return this.#viewer; }
  set viewer(value: boolean) { this.#viewer = value; }
  /** How many reads fail first. */
  #down = 0;
  get down() { return this.#down; }
  set down(value: number) { this.#down = value; }
  readonly #asked: [string, unknown][] = [];
  get asked() { return this.#asked; }

  constructor(
    private readonly browser: Browser,
    private readonly origin: string,
    private readonly cloud = true,
  ) {}

  private async copies(route: Route) {
    const request = route.request();
    if (request.method() === 'GET' && this.#down > 0) {
      this.#down -= 1;
      return json(route, 503, { error: 'restarting' });
    }
    if (request.method() === 'GET') return json(route, 200, { copy: this.#copy });
    const stopped = new URL(request.url()).searchParams.get('id');
    this.#asked.push([request.method(), stopped ?? request.postDataJSON()]);
    if (this.#refusal !== null) return json(route, 415, { error: this.#refusal });
    if (this.#slow !== null) await this.#slow;
    if (request.method() === 'POST') this.#copy = Fixture.copy();
    else if (this.#copy?.state === 'copying') this.#copy = { ...this.#copy, state: 'stopping' };
    else if (!this.#viewer) {
      const ended = this.#copy;
      this.#copy = null;
      return json(route, 200, { copy: ended });
    } else return json(route, 403, { error: 'viewers may only look' });
    return json(route, 202, { copy: this.#copy });
  }

  async open(): Promise<{ page: Page; errors: string[] }> {
    const context = await this.browser.newContext({ viewport: { width: 1280, height: 1400 }, locale: 'en-US' });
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
    await page.route('**/api/vms', (route) => json(route, 200, Fixture.vms(this.#uploads)));
    await page.route('**/api/vms/images/cloud*', (route) => this.copies(route));
    await page.route('**/cloud/api/me', (route) => json(route, this.cloud ? 200 : 404, { login: 'eva' }));
    await page.route('**/cloud/api/files?*', (route) =>
      json(route, 200, {
        folder: { path: '' },
        entries: [Fixture.file('router.qcow2', 1000), Fixture.file('huge.qcow2', 9000), Fixture.file('letter.docx', 10)],
      }),
    );
    await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
    await page.goto(`${this.origin}/machines`);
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
