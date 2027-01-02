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

import assert from './assert.ts';
import { acts, type AppPage, bar, open, shot, stop, synced, appRows } from './app-frame.ts';
import { runner } from './harness.ts';

const { check, finish } = runner();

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
    assert.deepEqual(await page.evaluate(() => (window as unknown as AppPage).__violations), []);
    await close();
  });
}

await check('a desktop with its buttons on the left has them over the sidebar', async () => {
  const { page, close } = await open({ controls: 'left' });
  const held = page.locator('[data-losos-app-slot=window-left]');
  assert.equal((await held.boundingBox())?.x, 0);
  assert.deepEqual(await held.locator('button').evaluateAll((all) => all.map((at) => at.title)), ['Close', 'Minimize']);
  const logo = await page.locator('nav [data-losos-app-space] + div').boundingBox();
  const box = await held.boundingBox();
  assert.ok(logo !== null && box !== null && logo.y >= box.height);
  await shot(page, 'app-window-left');
  await close();
});

await check('a compositor with buttons of its own leaves none in the page', async () => {
  const { page, close } = await open({ controls: 'none' });
  assert.equal(await page.locator('[data-losos-app-slot^=window] button, [data-losos-app-corner] button').count(), 0);
  await page.keyboard.press('Control+Shift+O');
  assert.ok((await acts(page)).includes('switch-box'));
  await shot(page, 'app-window-none');
  await close();
});

await check('the icon theme draws the buttons, and a change of it shows at once', async () => {
  const { page, close } = await open({ controls: 'page' });
  const drawn = `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><path d="M2 2h12v12H2z"/></svg>`;
  const next = bar('page', { close: `data:image/svg+xml;base64,${btoa(drawn)}` });
  await page.evaluate((to) => (window as unknown as AppPage).__LOSOS_APP__?.window(to), next);
  const held = page.locator('[data-losos-app-slot=window]');
  const mask = await held.getByRole('button', { name: 'Close' }).locator('span').evaluate((at) => getComputedStyle(at).maskImage);
  assert.ok(mask.includes('data:image/svg+xml'));
  assert.equal(await held.locator('svg').count(), 2);
  assert.deepEqual(await page.evaluate(() => (window as unknown as AppPage).__violations), []);
  await close();
});

await check('its actions are on the Overview, and nothing on syncing is in the sidebar', async () => {
  const { page, close } = await open({ controls: 'page' });
  const actions = page.locator('main [data-losos-app-slot=actions]');
  await actions.getByRole('button', { name: 'Switch box' }).click();
  await synced(page, true, { stays: true });
  assert.equal(await page.locator('nav .losos-app-button').count(), 0);
  assert.ok((await acts(page)).includes('switch-box'));
  await close();
});

await check('how sync is doing is in Settings, on the page of the person\'s account', async () => {
  const { page, close } = await open({ controls: 'page', path: '/settings/account' });
  await synced(page, false);
  const held = await appRows(page);
  await held.getByRole('button', { name: 'Sync files to this device' }).click();
  await synced(page, true, { stays: true });
  await held.getByRole('button', { name: 'Up to date' }).click();
  await held.getByRole('button', { name: 'Keep syncing when the window is closed', pressed: true }).click();
  await held.scrollIntoViewIfNeeded();
  await shot(page, 'app-window-sync');
  await held.getByRole('button', { name: 'Stop syncing' }).click();
  const done = await acts(page);
  const due = ['sync-on', 'open-folder', 'stay', 'sync-off'];
  assert.deepEqual(due.filter((name) => !done.includes(name)), []);
  await close();
});

await check('the options of the app come first on that page, and a small window shows them', async () => {
  const { page, close } = await open({ controls: 'page', path: '/settings/account' });
  await synced(page, false);
  const held = await appRows(page);
  const own = await held.boundingBox();
  const next = await page.getByTestId('folds-toggle-all').boundingBox();
  assert.ok(own !== null && next !== null && own.y + own.height <= next.y && own.y + own.height <= 800);
  const rows = await held.locator('.losos-app-button').evaluateAll((all) => all.map((at) => at.title || at.textContent));
  assert.deepEqual(rows, ['Sync files to this device', 'Set up this computer', 'Switch box']);
  for (const name of rows) await held.getByRole('button', { name: `${name}` }).click();
  const done = await acts(page);
  assert.deepEqual(['sync-on', 'set-up', 'switch-box'].filter((name) => !done.includes(name)), []);
  assert.deepEqual(await page.evaluate(() => (window as unknown as AppPage).__violations), []);
  await shot(page, 'app-window-options');
  await close();
});

await check('with the spare key, which has no account page, sync stays in the sidebar', async () => {
  const { page, close } = await open({ controls: 'page', spareKey: true });
  await synced(page, true);
  await page.locator('nav [data-losos-app-slot=sync]').getByRole('button', { name: 'Stop syncing' }).click();
  assert.ok((await acts(page)).includes('sync-off'));
  await close();
});

await check('the top of the window moves it, and a button there does not', async () => {
  const { page, close } = await open({ controls: 'page' });
  await page.mouse.move(600, 6);
  await page.mouse.down();
  await page.mouse.up();
  assert.ok((await acts(page)).includes('drag'));
  await page.evaluate(() => ((window as unknown as AppPage).__acts.length = 0));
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
  const { page, close } = await open({ path: '/settings/account' });
  await page.getByTestId('account-details').or(page.getByTestId('folds-toggle-all')).first().waitFor();
  assert.equal(await page.getByTestId('app-options').count(), 0);
  assert.equal(await page.locator(':is([data-losos-app-slot], [data-losos-app-space]):visible').count(), 0);
  assert.equal(await page.evaluate(() => document.documentElement.dataset.lososApp), undefined);
  await close();
});

await check('a tile 300 pixels wide keeps a setting and its field side by side', async () => {
  const { page, close } = await open({ controls: 'none', width: 300, path: '/settings/network' });
  const label = page.getByText('This box is called', { exact: true });
  await label.waitFor();
  const lines = await label.evaluate((at) => at.getClientRects().length);
  assert.ok(lines <= 2, `the label takes ${lines} lines`);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  await shot(page, 'app-window-tile');
  await close();
});

await stop();
finish();
