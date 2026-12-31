/* A page of the web UI as the LosOS app's window has it: nginx's cookie, and
 * the app's own script with a stand-in for the app that notes each press. */

import type { Page } from 'playwright';
import { accountRoutes, person } from './app-account.ts';
import { launch, serve, shellRoutes } from './harness.ts';
import { toursSeen } from './tours-seen';

const src = `${import.meta.dirname}/../src-tauri/src`;
const buttons = await Bun.file(`${src}/buttons.js`).text();
/** What the app runs first on every page (src/frame/look.rs). */
const locked = await Bun.file(`${src}/locked.js`).text();
const frame = locked + (await Bun.file(`${src}/frame.js`).text()).replace('__LOSOS_BUTTONS__', () => buttons);
const drawings = await Bun.file(`${src}/controls.json`).json();
const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();

export type AppPage = {
  __acts: string[];
  __violations: string[];
  __LOSOS_APP__?: { window(next: Bar): void; sync(next: { on: boolean; label: string; state: string; stays?: boolean }): void; chosen(id: string): void; glass(next: { behind: boolean; amount: number | null }): void; zoomed(factor: number): void };
  __given?: Given;
};

/** What the page gave macOS's menu bar. */
export interface Given {
  pages: { label: string; to: string; children: { label: string; to: string }[] }[];
  app: { name: string; actions: { id: string; title: string }[] };
}

interface Bar {
  controls: string;
  left: string[];
  right: string[];
  icons: Record<string, string>;
}
/** A desktop's layout, as src-tauri/src/titlebar.rs hands it to the page. */
export const bar = (controls: string, icons = {}): Bar => ({
  controls,
  left: controls === 'left' ? ['close', 'minimize'] : [],
  right: controls === 'page' ? ['minimize', 'maximize', 'close'] : [],
  icons,
});

/** The app's own drawings, read from the file that holds them. */
const rust = await Bun.file(`${src}/frame/look.rs`).text();
const path = (name: string) => {
  const found = new RegExp(`"${name}",[^"]*(?:"tui[^"]*"\\),\\s*|String::new\\(\\), )"([^"]+)"`).exec(rust)?.[1];
  if (!found) throw new Error(`src/frame/look.rs has no drawing for ${name}`);
  return found;
};
const button = (name: string, label: string) => ({ name, label });
const named = (name: string, label: string) => ({ ...button(name, label), path: path(name) });
const look = (controls: string, style = 'gnome', locks = false) => ({
  locks,
  bar: bar(controls),
  look: style,
  setUp: true,
  menus: controls === 'system',
  grip: 40,
  drawings,
  sync: { off: named('sync-on', 'Sync files to this device'), on: named('open-folder', ''), stop: named('sync-off', 'Stop syncing'), stay: button('stay', 'Keep syncing when the window is closed') },
  window: [button('minimize', 'Minimize'), button('maximize', 'Maximize'), button('close', 'Close')],
  actions: [named('set-up', 'Set up this computer'), named('switch-box', 'Switch box')],
});

interface Asked {
  controls?: 'page' | 'left' | 'none' | 'system';
  style?: string;
  width?: number;
  script?: boolean;
  path?: string;
  agent?: string;
  /** A phone's screen, which fingers can enlarge the page on. */
  phone?: boolean;
  locks?: boolean;
  /** Signed in with the box's spare key, which has no account. */
  spareKey?: boolean;
}

export async function open({ controls, style, width = 1180, script = true, path = '/', agent, phone = false, locks, spareKey = false }: Asked) {
  const context = await toursSeen(await browser.newContext({ viewport: { width, height: 800 }, ...(agent && { userAgent: agent }), hasTouch: phone, isMobile: phone }));
  const page = await context.newPage();
  if (controls) await context.addCookies([{ name: 'losos_app', value: controls, url: origin }]);
  await page.addInitScript(() => {
    const w = window as unknown as AppPage & { __TAURI_INTERNALS__: unknown };
    w.__acts = [];
    w.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => w.__violations.push(e.violatedDirective));
    w.__TAURI_INTERNALS__ = {
      invoke: async (_command: string, args: { name: string; given?: unknown }) => {
        if (args.name === 'menus') w.__given = args.given as Given;
        w.__acts.push(args.name);
        return w.__acts.includes('maximize');
      },
    };
  });
  if (controls && script) await page.addInitScript(frame.replace('__LOSOS_FRAME__', JSON.stringify(look(controls, style, locks))));
  await page.route('**/api/**', (route) => route.fulfill({ status: 200, contentType: 'application/json', body: '{}' }));
  await shellRoutes(page, spareKey ? { ...person, spareKey } : person);
  for (const [at, body] of Object.entries(accountRoutes)) {
    await page.route(`**${at}`, (route) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }));
  }
  await page.goto(`${origin}${path}`);
  await page.locator('.losos-shell').first().waitFor();
  return { page, close: () => context.close() };
}

export const shot = async (page: Page, name: string) => {
  if (Bun.env.LOSOS_SHOTS) await page.screenshot({ path: `${Bun.env.LOSOS_SHOTS}/${name}.png` });
};
export const acts = (page: Page) => page.evaluate(() => (window as unknown as AppPage).__acts);

/** The app says how syncing is doing. */
export const synced = (page: Page, on: boolean, more: { stays?: boolean } = {}) =>
  page.evaluate((next) => (window as unknown as AppPage).__LOSOS_APP__?.sync(next), { on, label: 'Up to date', state: 'synced', ...more });

/** Its rows in Settings › Your account, unfolded. */
export const syncRows = async (page: Page) => {
  const fold = page.getByRole('button', { name: 'Files on this device' });
  await fold.waitFor();
  if ((await fold.getAttribute('aria-expanded')) === 'false') await fold.click();
  return page.locator('main [data-losos-app-slot=sync]');
};

export const stop = async () => {
  await browser.close();
  await closeServer();
};
