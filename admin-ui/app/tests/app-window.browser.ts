/* The LosOS app's window in the web UI: no title bar, so the app's own
 * script (src-tauri/src/frame.js) puts the window's buttons and its actions
 * into the places the sidebar keeps for them (src/components/app-slots.tsx).
 *
 * What is checked, under the box's own policy: the buttons are in
 * the window's top right corner and each reaches the app; the page makes the space by nginx's
 * cookie before the script runs; macOS keeps its own buttons and only the
 * space; a narrow window has them there too; a browser has no trace.
 *
 * LOSOS_SHOTS=<dir> also writes a screenshot of each there. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { toursSeen } from './tours-seen';

const src = `${import.meta.dirname}/../src-tauri/src`;
const frame = await Bun.file(`${src}/frame.js`).text();
const drawings = await Bun.file(`${src}/controls.json`).json();
const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

type InPage = {
  __acts: string[];
  __violations: string[];
  __LOSOS_APP__?: { sync(next: { on: boolean; label: string; state: string }): void };
};

const named = (name: string, label: string) => ({ name, label, path: 'M2 2h12v12H2z' });
const look = (controls: string, style = 'gnome') => ({
  controls,
  look: style,
  setUp: true,
  grip: 40,
  drawings,
  sync: { off: named('sync-on', 'Sync files to this device'), on: named('open-folder', ''), stop: named('sync-off', 'Stop syncing') },
  window: [named('minimize', 'Minimize'), named('maximize', 'Maximize'), named('close', 'Close')],
  actions: [named('set-up', 'Set up this computer'), named('switch-box', 'Switch box')],
});

interface Asked {
  controls?: 'page' | 'system';
  style?: string;
  width?: number;
  script?: boolean;
  path?: string;
  agent?: string;
}

async function open({ controls, style, width = 1180, script = true, path = '/', agent }: Asked) {
  const context = await toursSeen(await browser.newContext({ viewport: { width, height: 800 }, ...(agent && { userAgent: agent }) }));
  const page = await context.newPage();
  if (controls) await context.addCookies([{ name: 'losos_app', value: controls, url: origin }]);
  await page.addInitScript(() => {
    const w = window as unknown as InPage & { __TAURI_INTERNALS__: unknown };
    w.__acts = [];
    w.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => w.__violations.push(e.violatedDirective));
    w.__TAURI_INTERNALS__ = {
      invoke: async (_command: string, args: { name: string }) => {
        w.__acts.push(args.name);
        return w.__acts.includes('maximize');
      },
    };
  });
  if (controls && script) await page.addInitScript(frame.replace('__LOSOS_FRAME__', JSON.stringify(look(controls, style))));
  await page.route('**/api/**', (route) => route.fulfill({ status: 200, contentType: 'application/json', body: '{}' }));
  await shellRoutes(page);
  await page.goto(`${origin}${path}`);
  await page.locator('.losos-shell').first().waitFor();
  return { page, close: () => context.close() };
}

const shot = async (page: Page, name: string) => {
  if (Bun.env.LOSOS_SHOTS) await page.screenshot({ path: `${Bun.env.LOSOS_SHOTS}/${name}.png` });
};
const acts = (page: Page) => page.evaluate(() => (window as unknown as InPage).__acts);

for (const style of ['gnome', 'windows']) {
  await check(`the window's buttons are in its top right corner, ${style}`, async () => {
    const { page, close } = await open({ controls: 'page', style });
    const held = page.locator('[data-losos-app-slot=window]');
    const box = await held.boundingBox();
    assert.equal(box?.y, 0);
    // The scroll bar's own lane is outside of it.
    assert.ok(box.x + box.width >= 1164);
    const first = await page.locator('[data-shell-body] > main > *').first().boundingBox();
    assert.ok(first !== null && first.y >= box.height);
    for (const name of ['Minimize', 'Maximize', 'Close']) await held.getByRole('button', { name }).click();
    const done = await acts(page);
    assert.deepEqual(['minimize', 'maximize', 'close'].filter((name) => !done.includes(name)), []);
    await page.mouse.move(700, 500);
    await shot(page, `app-window-${style}`);
    assert.deepEqual(await page.evaluate(() => (window as unknown as InPage).__violations), []);
    await close();
  });
}

await check('its actions and how sync is doing are at the sidebar\'s foot', async () => {
  const { page, close } = await open({ controls: 'page' });
  const held = page.locator('nav [data-losos-app-slot=actions]');
  await held.getByRole('button', { name: 'Switch box' }).click();
  const sync = (on: boolean) =>
    page.evaluate((next) => (window as unknown as InPage).__LOSOS_APP__?.sync({ on: next, label: 'Up to date', state: 'synced' }), on);
  await sync(false);
  await held.getByRole('button', { name: 'Sync files to this device' }).click();
  await sync(true);
  await held.getByRole('button', { name: 'Up to date' }).click();
  await shot(page, 'app-window-sync');
  await held.getByRole('button', { name: 'Stop syncing' }).click();
  const done = await acts(page);
  const due = ['switch-box', 'sync-on', 'open-folder', 'sync-off'];
  assert.deepEqual(due.filter((name) => !done.includes(name)), []);
  await close();
});

await check('the top of the window moves it, and a button there does not', async () => {
  const { page, close } = await open({ controls: 'page' });
  await page.mouse.move(600, 6);
  await page.mouse.down();
  await page.mouse.up();
  assert.ok((await acts(page)).includes('drag'));
  await page.evaluate(() => ((window as unknown as InPage).__acts.length = 0));
  await page.locator('[data-losos-app-slot=window]').getByRole('button', { name: 'Minimize' }).click();
  assert.ok(!(await acts(page)).includes('drag'));
  await close();
});

await check('the space is there before the app puts anything in it', async () => {
  const { page, close } = await open({ controls: 'page', script: false });
  const main = page.locator('[data-shell-body] > main');
  assert.equal(await main.evaluate((at) => getComputedStyle(at).paddingTop), '40px');
  await close();
});

await check('macOS keeps its own buttons and the page only their space', async () => {
  const { page, close } = await open({ controls: 'system' });
  assert.equal((await page.locator('nav [data-losos-app-space]').boundingBox())?.height, 32);
  assert.equal(await page.locator('[data-losos-app-slot=window] button').count(), 0);
  assert.equal(await page.locator('[data-losos-app-corner]').count(), 0);
  await shot(page, 'app-window-macos');
  await close();
});

await check('a narrow window has them in the same corner', async () => {
  const { page, close } = await open({ controls: 'page', width: 440 });
  await page.locator('[data-losos-app-slot=window]').getByRole('button', { name: 'Close' }).click();
  assert.ok((await acts(page)).includes('close'));
  await shot(page, 'app-window-narrow');
  await close();
});

await check('the app on an iPhone is not told to install LosOS', async () => {
  for (const script of [true, false]) {
    const { page, close } = await open({ controls: 'page', width: 390, script, agent: 'Mozilla/5.0 (iPhone) LosOSApp/0.1.0' });
    await page.locator('[data-slot="bottom-nav"]').waitFor();
    assert.equal(await page.locator('[data-testid="install-offer"]').count(), script ? 0 : 1);
    await close();
  }
});

await check('a browser shows no trace of it', async () => {
  const { page, close } = await open({});
  assert.equal(await page.locator(':is([data-losos-app-slot], [data-losos-app-space]):visible').count(), 0);
  assert.equal(await page.evaluate(() => document.documentElement.dataset.lososApp), undefined);
  await close();
});

await browser.close();
await closeServer();
finish();
