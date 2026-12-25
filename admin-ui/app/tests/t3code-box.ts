/* A box for the checks of T3 Code (t3code-machine.browser.ts and
 * t3code-edge.browser.ts): the Machines page with every answer it asks for mocked. */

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

  /** The box's machine, which stands at `state`. */
  static view(state = 'ready', more: object = {}) {
    return { enabled: true, blocked: null, machine: { state, problem: null, ...more }, kept: false };
  }

  /** T3 Code is on and something it needs is missing. */
  static blocked(why: string) {
    return { ...Fixture.view(), blocked: why, machine: null };
  }

  /** T3 Code is off and left its disk. */
  static kept() {
    return { enabled: false, blocked: null, machine: null, kept: true };
  }

  /** What the box says of the T3 Code on its edge. */
  static edge(state: string, more: object = {}) {
    return { enabled: true, hosted: true, reason: null, state, code: null, url: null, sessions: 0, ...more };
  }

  /** The edge waits for the sign-in. */
  static waiting(more: object = {}) {
    return Fixture.edge('waiting', { ...Fixture.signIn(), ...more });
  }

  static away(reason: string) {
    return { ...Fixture.edge('starting'), hosted: false, reason, state: null };
  }
}

/** The box: what it answers, and what it was asked. */
export class T3CodeBox {
  private asked = 0;
  private askedEdge = 0;
  private edge: object = Fixture.away('notHosted');
  private settings: object = { hostName: 'kitchen', sharingMyStorage: true };
  private market: { status: number; body: unknown } | null = { status: 200, body: { available: false, reason: 'notOffered' } };
  private removed = 0;
  private readonly errors: string[] = [];

  constructor(private view: object, private status = 200) {}

  /** What the box answers from now on. */
  answer(view: object): void {
    this.view = view;
  }

  /** What the box says of its edge from now on. */
  answerEdge(edge: object): void {
    this.edge = edge;
  }

  asksEdge(): number {
    return this.askedEdge;
  }

  set(settings: object): void {
    this.settings = settings;
  }

  sell(market: { status: number; body: unknown } | null): void {
    this.market = market;
  }

  /** How often the page asked for the machine. */
  asks(): number {
    return this.asked;
  }

  /** How often the page deleted the disk. */
  removals(): number {
    return this.removed;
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
    await page.route('**/api/vms', (route) => (this.market === null ? undefined : json(route, this.market.status, this.market.body)));
    await page.route('**/api/t3code', (route) => {
      this.asked += 1;
      return json(route, this.status, this.view);
    });
    await page.route('**/api/t3code/edge', (route) => {
      this.askedEdge += 1;
      return json(route, 200, this.edge);
    });
    await page.route('**/api/t3code/remove', (route) => {
      this.removed += 1;
      this.view = { ...this.view, kept: false };
      return json(route, 200, { removed: true });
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
