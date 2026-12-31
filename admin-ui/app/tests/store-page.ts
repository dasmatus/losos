/* A signed-in box open on one page of the Store, for the store checks: the
 * real dist/ under the real policy, /api/* stubbed. */

import type { Browser, Page, Route } from 'playwright';
import assert from './assert.ts';
import type { RepairInput, Repairs } from '../src/graph/box/repairs-types.ts';
import type { Deployed } from './deployed-fixtures.ts';
import { repairs as noRepairs } from './repairs-fixtures.ts';
import { shellRoutes, type ShellMe } from './harness.ts';
import type { Pin } from './pins-fixtures.ts';
import { stubStoreApi, type StoreStub, type StubOptions } from './store-stub.ts';
import { toursSeen } from './tours-seen.ts';

declare global {
  interface Window {
    __violations: string[];
  }
}

const person = (name: string, admin: boolean): ShellMe => ({
  name: name.toLowerCase(),
  displayName: name,
  groups: admin ? ['losos-admins'] : [],
  admin,
  spareKey: false,
  sections: admin ? ['storage', 'apps'] : ['apps'],
  shared: [],
});

export const owner = (): ShellMe => person('Matus', true);
export const member = (): ShellMe => person('Guest', false);

const settings = {
  sharingMyStorage: true, sharingLocally: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false,
  clusterEnable: true, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00',
  hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false,
};

const assistant = (slug: string, display: string, enabled = true) =>
  ({ slug, display, prompt: '', clearance: 'private', owner: 'matus', enabled, color: '', icon: '' });

/** GET /api/tag: two assistants that are on and one that is off. */
const tagView = () => ({
  levels: [],
  areas: [{ kind: 'mail', owner: 'matus', ref: 'inbox', level: 'internal' }],
  skills: [{ slug: 'triage', display: 'Triage', prompt: '', enabled: true }],
  clearance: 'private',
  jobs: [],
  conversations: [],
  assistants: [assistant('loso', 'Loso'), assistant('helper', 'Helper'), assistant('off', 'Switched off', false)],
});

export interface OpenOptions extends StubOptions {
  me?: ShellMe;
  /** The `?view=` to open; none is the Store itself. */
  view?: string;
  rail?: boolean;
  tag?: unknown;
  deployed?: Deployed[];
  /** Off unless a check says otherwise. */
  repairs?: Repairs;
  width?: number;
}

/** What a check file starts once: the browser and the served dist/. */
export interface Ground {
  browser: Browser;
  origin: string;
}

export interface OpenedStore extends StoreStub {
  page: Page;
  /** What /api/services answers; a check changes it in place. */
  deployed: Deployed[];
  /** What /api/repairs answers, changed in place too, and what it was asked. */
  repairs: Repairs;
  asked: RepairInput[];
  /** The pins the box keeps. */
  pins: Pin[];
  /** No page error and no refused request; then closes the page. */
  clean: () => Promise<void>;
}

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

export async function openStore({ browser, origin }: Ground, options: OpenOptions = {}): Promise<OpenedStore> {
  const page = await browser.newPage({ viewport: { width: options.width ?? 1280, height: 900 }, locale: 'en-US' });
  await toursSeen(page);
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.addInitScript((rail: boolean) => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (event) =>
      window.__violations.push(`${event.violatedDirective} ${event.blockedURI}`),
    );
    window.sessionStorage.setItem('losos-token', 'a'.repeat(64));
    if (rail) window.localStorage.setItem('losos-sidebar', 'collapsed');
  }, options.rail === true);
  await shellRoutes(page, options.me ?? owner());
  await page.route('**/api/health', (route) => json(route, { ok: true }));
  await page.route('**/api/state', (route) => json(route, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, settings));
  await page.route('**/api/status', (route) => json(route, { state: 'idle', progress: 0, message: '' }));
  const deployed = [...(options.deployed ?? [])];
  const pins: Pin[] = [];
  await page.route('**/api/apps', (route) => json(route, { available: true, apps: [] }));
  await page.route('**/api/services', (route) => json(route, { services: deployed }));
  const repairs = options.repairs ?? noRepairs({ enabled: false });
  const asked: RepairInput[] = [];
  await page.route('**/api/repairs', (route) => {
    if (route.request().method() === 'POST') asked.push(route.request().postDataJSON() as RepairInput);
    return json(route, repairs);
  });
  await page.route('**/api/pins', (route) => {
    if (route.request().method() === 'PUT') pins.splice(0, pins.length, ...(route.request().postDataJSON() as { pins: Pin[] }).pins);
    return json(route, { pins, limit: 24 });
  });
  await page.route('**/api/tag', (route) => json(route, options.tag ?? tagView()));
  await page.route('**/api/user-apps', (route) =>
    json(route, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );
  const stub = await stubStoreApi(page, options);
  const view = options.view === undefined ? '' : `?view=${options.view}`;
  await page.goto(`${origin}/apps${view}`, { waitUntil: 'networkidle' });
  await page.getByTestId('store-shelf').waitFor();

  const shots = Bun.env.SCREENSHOTS;
  if (shots !== undefined) {
    await page.screenshot({ path: `${shots}/store-${options.view ?? 'all'}-${(options.me ?? owner()).name}-${options.width ?? 1280}.png` });
  }
  const clean = async (): Promise<void> => {
    assert.deepEqual(errors, [], 'page errors');
    assert.deepEqual(await page.evaluate(() => window.__violations), [], 'CSP violations');
    await page.close();
  };
  return { ...stub, page, deployed, repairs, asked, pins, clean };
}

/** The rows of the catalogue on screen, by name. */
export const rowOf = (page: Page, name: string) => page.getByTestId('store-item').filter({ hasText: name });
