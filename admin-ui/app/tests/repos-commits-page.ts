/* The stand-in box behind repos-commits.browser.ts: a repository with three
 * commits, one of them a merge, and what is asked of it. */

import type { Browser, Page, Request, Route } from 'playwright';
import assert from './assert.ts';
import { shellRoutes } from './harness.ts';
import { fixtureFiles } from './repos-files-fixtures.ts';
import { fixtureMe, fixtureRepo } from './repos-fixtures.ts';

/** The ids of the commits, newest first, and of the one a way back makes. */
export function fixtureIds() {
  return { newest: 'e'.repeat(40), merge: 'd'.repeat(40), first: 'a1'.repeat(20), made: 'f'.repeat(40) };
}

const author = { name: 'Eva', email: 'eva@box' };

function commits() {
  const { newest, merge, first } = fixtureIds();
  const at = (hour: number) => `2026-10-21T0${hour}:00:00Z`;
  return [
    { sha: newest, author, date: at(9), subject: 'Take the peas out', body: '' },
    { sha: merge, author, date: at(8), subject: 'Water before the storm', body: 'The forecast names it.\n\n- two days before' },
    { sha: first, author, date: at(7), subject: 'First notes', body: '' },
  ];
}

export interface Garden {
  /** What the box answers to a way back: a status and a body. */
  back?: () => [number, unknown];
  push?: boolean;
  width?: number;
  locale?: string;
}

/** The commits in one browser window. */
export class CommitsPage {
  readonly #page: Page;
  readonly #errors: string[] = [];
  readonly #wrote: unknown[] = [];
  readonly #garden: Garden;

  constructor(page: Page, garden: Garden) {
    this.#page = page;
    this.#garden = garden;
  }

  static async open(browser: Browser, origin: string, at: string, garden: Garden = {}): Promise<CommitsPage> {
    const { width = 1280, locale = 'en-US' } = garden;
    const on = new CommitsPage(await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: Bun.env.GIT_SHOTS ? 2 : 1, locale }), garden);
    on.page.on('pageerror', (error) => on.#errors.push(String(error)));
    await on.#answer();
    await on.page.goto(`${origin}/repos/notshared/notes/${at}`);
    return on;
  }

  get page(): Page {
    return this.#page;
  }

  get wrote(): unknown[] {
    return this.#wrote;
  }

  async #answer(): Promise<void> {
    const json = (route: Route, status: number, body: unknown) =>
      route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
    await shellRoutes(this.#page);
    await this.#page.route('**/api/health', (route) => json(route, 200, { ok: true }));
    await this.#page.route('**/api/profiles', (route) => json(route, 200, { people: [] }));
    await this.#page.route('**/repos/api/v1/**', (route) => {
      const [status, body] = this.#told(route.request());
      return json(route, status, body);
    });
  }

  #told(request: Request): [number, unknown] {
    const { pathname, searchParams } = new URL(request.url());
    const path = pathname.replace('/repos/api/v1', '');
    const inside = path.replace('/repos/notshared/notes', '');
    const [newest] = commits();
    if (path === '/user') return [200, fixtureMe()];
    if (inside === '') return [200, { ...fixtureRepo(), permissions: { admin: false, push: this.#garden.push ?? true, pull: true } }];
    if (inside === '/commits') return [200, commits()];
    const head = { sha: newest!.sha, subject: newest!.subject, date: newest!.date, author: author.name };
    if (inside === '/branches') return [200, [{ name: 'main', default: true, commit: head }]];
    if (inside === '/contents') return [200, { type: 'dir', path: '', commit: searchParams.get('ref'), entries: [] }];
    const sha = /^\/commits\/([0-9a-f]+)(\/restore)?$/u.exec(inside);
    if (sha?.[2] !== undefined) {
      this.#wrote.push(request.postDataJSON());
      return this.#garden.back?.() ?? [201, { ...newest, sha: fixtureIds().made }];
    }
    return sha === null ? [404, { message: `no stand-in for ${path}` }] : this.#commit(sha[1]!, searchParams.get('ref') ?? 'main');
  }

  #commit(sha: string, ref: string): [number, unknown] {
    const { newest, merge, first, made } = fixtureIds();
    const on = (ahead_by: number) => (ref === 'main' ? { name: 'main', sha: newest, ahead_by } : null);
    const [top, middle, last] = commits();
    const pages = [
      { ...top, parents: [merge], files: [], branch: on(0) },
      { ...middle, parents: [first, 'c'.repeat(40)], files: fixtureFiles(), branch: on(1) },
      { ...last, parents: [], files: fixtureFiles().slice(0, 1), branch: on(2) },
      { ...top, sha: made, subject: 'Go back to ddddddd: Water before the storm', parents: [newest], files: [], branch: on(0) },
    ];
    const page = pages.find((one) => one.sha === sha);
    return page === undefined ? [404, { message: 'no commit' }] : [200, page];
  }

  async shot(name: string): Promise<void> {
    if (Bun.env.GIT_SHOTS) await this.#page.screenshot({ path: `${Bun.env.GIT_SHOTS}/${name}.png` });
  }

  async close(): Promise<void> {
    assert.deepEqual(this.#errors, [], `page errors: ${this.#errors.join('\n')}`);
    const wide = await this.#page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    assert.ok(wide <= 0, `the page scrolls sideways by ${wide}px`);
    await this.#page.close();
  }
}
