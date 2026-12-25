/* A box for the checks of the T3 Code machines (t3code-machines.browser.ts):
 * the Machines page with every answer it asks for mocked. */

import assert from './assert.ts';
import type { Browser, Page, Route } from 'playwright';

const doc = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

export class Fixture {
  private static readonly code = 'BGBW-THGW';
  private static readonly url = `https://accounts.t3.codes/device?user_code=${Fixture.code}`;

  static signIn() {
    return { code: Fixture.code, url: Fixture.url };
  }

  static machine(number: number, state: string, more: object = {}) {
    return { number, state, code: null, url: null, problem: null, ...more };
  }

  static waiting(number: number, url: string | null = Fixture.url) {
    return Fixture.machine(number, 'waiting', { code: Fixture.code, url });
  }

  static view(more: object = {}) {
    return { enabled: true, blocked: null, machines: [Fixture.waiting(1)], kept: [], ...more };
  }
}

/** The box: what it answers, and what it was asked. */
export class T3CodeBox {
  private asked = 0;
  private settings: object = { hostName: 'kitchen', sharingMyStorage: true };
  private market: { status: number; body: unknown } | null = { status: 200, body: { available: false, reason: 'notOffered' } };
  private readonly removed: unknown[] = [];
  private readonly applied: string[] = [];
  private readonly errors: string[] = [];

  constructor(private view: object, private status = 200) {}

  /** What the box answers from now on. */
  answer(view: object): void {
    this.view = view;
  }

  set(settings: object): void {
    this.settings = settings;
  }

  sell(market: { status: number; body: unknown } | null): void {
    this.market = market;
  }

  /** How often the page asked for the machines. */
  asks(): number {
    return this.asked;
  }

  removals(): unknown[] {
    return this.removed;
  }

  applies(): string[] {
    return this.applied;
  }

  async open(browser: Browser, origin: string): Promise<Page> {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
    await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin });
    const page = await context.newPage();
    page.on('pageerror', (error) => this.errors.push(error.message));
    await page.route('**/api/**', (route) => json(route, 200, {}));
    await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
    await page.route('**/api/me', (route) =>
      json(route, 200, { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: true }),
    );
    await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
    await page.route('**/api/settings', (route) => json(route, 200, this.settings));
    await page.route('**/api/options', (route) =>
      json(route, 200, { available: true, version: doc.version, options: doc.options.map((o: object) => ({ ...o, set: null })), stray: [], excluded: {} }),
    );
    await page.route('**/api/apply', (route) => {
      this.applied.push(route.request().postData() ?? '');
      return json(route, 202, { job: 'job-1', state: 'building' });
    });
    await page.route('**/api/vms', (route) => (this.market === null ? undefined : json(route, this.market.status, this.market.body)));
    await page.route('**/api/t3code', (route) => {
      this.asked += 1;
      return json(route, this.status, this.view);
    });
    await page.route('**/api/t3code/remove', (route) => {
      const asked = route.request().postDataJSON();
      this.removed.push(asked);
      this.view = { ...this.view, kept: [] };
      return json(route, 200, { removed: asked.number });
    });
    await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
    await page.goto(`${origin}/machines`);
    return page;
  }

  /** Closes the page, which must have thrown nothing. */
  async done(page: Page): Promise<void> {
    assert.deepEqual(this.errors, []);
    await page.context().close();
  }
}
