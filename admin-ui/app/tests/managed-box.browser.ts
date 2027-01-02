/* The admin pages of a box that joined a local edge gateway
 * (src/lib/managed.ts).
 *
 * What is checked: the pages whose options the gateway sets stand under
 * "Managed by the edge" and link to the gateway; their controls are locked,
 * and the box's own way out of the home network is not; Leave on the Mesh
 * page gives everything back; a box that joined none has none of it; and a
 * person who is no administrator keeps their sidebar. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { runner } from './harness.ts';
import { closeAll, managed, open, url } from './joined-box.ts';

const { check, finish } = runner();

const strip = (page: Page) => page.getByTestId('managed-strip');
const section = (page: Page) => page.getByRole('navigation').getByRole('button', { name: 'Managed by the edge' });

console.log('admin-ui joined box checks');

await check('the pages the gateway sets stand in one section and link to the gateway', async () => {
  const { page, context, errors } = await open('/settings/security');
  await strip(page).waitFor();
  assert.match(await strip(page).innerText(), /Office edge sets the options on this page/);
  assert.equal(await strip(page).getByRole('link', { name: 'Change on the gateway' }).getAttribute('href'), `${url}/manage/settings`);
  assert.equal(await section(page).getAttribute('aria-expanded'), 'true');
  const nav = page.getByRole('navigation');
  for (const name of ['Mesh', 'Network', 'Security', 'Hardware', 'AI', 'Features', 'Advanced', 'History']) {
    assert.equal(await nav.getByRole('link', { name, exact: true }).count(), 1, `${name} in the sidebar`);
  }
  assert.deepEqual(errors, []);
  await context.close();
});

await check('their controls are locked, all but the options that stay the box\'s own', async () => {
  for (const path of ['/settings/security', '/settings/hardware', '/settings/features', '/settings/ai']) {
    const { page, context } = await open(path);
    await strip(page).waitFor();
    const switches = page.locator('main').getByRole('switch');
    assert.ok((await switches.count()) > 0, `${path} has no switch`);
    for (const one of await switches.all()) {
      const name = await one.evaluate((input) => input.closest('[data-option]')?.getAttribute('data-option') ?? null);
      const own = name !== null && !managed.has(name);
      assert.equal(await one.isDisabled(), !own, `${path}: ${name}`);
    }
    await context.close();
  }
});

await check('every greyed switch says who sets it, and links to that switch there', async () => {
  const pages: [string, string[]][] = [
    ['/settings/mesh', ['cluster.enable', 'cluster.shareCompute', 'sharingLocally']],
    ['/settings/security', ['hardening.usbguard', 'hardening.malloc', 'hardening.nosmt']],
    ['/settings/hardware', ['gpu.enable']],
    ['/settings/features', []],
    ['/settings/ai', []],
  ];
  for (const [path, expected] of pages) {
    const { page, context } = await open(path);
    await strip(page).waitFor();
    const folds = page.getByTestId('folds-toggle-all');
    if ((await folds.count()) > 0 && (await folds.getAttribute('aria-pressed')) !== 'true') await folds.click();
    for (const one of await page.locator('main').getByRole('switch').all()) {
      if (!(await one.isDisabled())) continue;
      const row = page.locator('main [data-option]').filter({ has: page.locator(`[id="${await one.getAttribute('id')}"]`) });
      const option = await row.getAttribute('data-option');
      const link = row.locator('a[data-held]');
      assert.equal(await link.getAttribute('href'), `${url}/manage/settings#${option}`, `${path}: ${option}`);
      assert.match(await link.innerText(), /Set on Office edge/);
      const why = await row.locator('[data-why]').getAttribute('id');
      assert.ok((await one.getAttribute('aria-describedby'))?.split(' ').includes(why ?? ''), `${option} is read with its reason`);
    }
    for (const option of expected) assert.equal(await page.locator(`a[data-held="${option}"]`).count(), 1, option);
    await context.close();
  }
});

await check("the box's own link out of the home network stays open", async () => {
  const { page, context } = await open('/settings/network');
  await strip(page).waitFor();
  assert.equal(await page.getByLabel('Called').first().isDisabled(), true);
  const outside = page.getByRole('switch', { name: /Reachable from outside/ });
  assert.equal(await outside.isDisabled(), false);
  await context.close();
});

await check('the Mesh page lists what the gateway changed, and who did it', async () => {
  const { page, context, errors } = await open('/settings/mesh');
  const list = page.getByTestId('gateway-changes');
  await list.waitFor();
  const text = await list.innerText();
  assert.match(text, /later: true\s+eva, /);
  assert.match(text, /called: default\s+With the manage key, /);
  assert.match(text, /POST \/api\/apps\/compose \(refused\)\s+Administrator not named, /);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('Leave on the Mesh page gives the pages back', async () => {
  const { page, context, posts, errors } = await open('/settings/mesh');
  const row = page.getByTestId('joined-gateway');
  await row.waitFor();
  assert.match(await row.innerText(), /This box joined Office edge/);
  assert.match(await row.innerText(), /Managing/);
  await row.getByRole('button', { name: 'Leave' }).click();
  await page.getByText('This box left Office edge', { exact: true }).first().waitFor();
  assert.deepEqual(posts, [{ url: null }]);
  await row.waitFor({ state: 'detached' });
  await section(page).waitFor({ state: 'detached' });
  assert.equal(await strip(page).count(), 0);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a box that joined no gateway has none of it', async () => {
  const { page, context } = await open('/settings/security', { joined: false });
  await page.locator('main').getByRole('switch').first().waitFor();
  assert.equal(await strip(page).count(), 0);
  assert.equal(await section(page).count(), 0);
  assert.equal(await page.locator('main').getByRole('switch').first().isDisabled(), false);
  await context.close();
});

await check('a person who is no administrator keeps their sidebar', async () => {
  const { page, context } = await open('/', { admin: false });
  await page.getByRole('navigation').first().waitFor();
  assert.equal(await section(page).count(), 0);
  await context.close();
});

await closeAll();
finish();
