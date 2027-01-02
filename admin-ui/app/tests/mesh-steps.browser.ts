/* The Mesh page of a box a gateway manages (src/screens/settings/
 * mesh-steps.tsx): three steps with one button, the one to press next, and
 * everything else of the page in one closed fold. */

import assert from './assert.ts';
import { runner } from './harness.ts';
import { closeAll, open, url } from './joined-box.ts';

const { check, finish } = runner();
const shots: string | undefined = Bun.env.LOSOS_SHOTS;
type Opened = Awaited<ReturnType<typeof open>>;

const states = (page: Opened['page']) =>
  page.locator('[data-step]').evaluateAll((all) => all.map((one) => `${one.getAttribute('data-step')} ${one.getAttribute('data-step-state')}`));
const target = (page: Opened['page']) => page.locator('[data-step-state="now"] a[data-opens]');
const shot = async (page: Opened['page'], name: string) => {
  if (shots !== undefined) await page.screenshot({ path: `${shots}/${name}.png` });
};

console.log('admin-ui steps into the mesh');

await check('a box that just connected has one button, to the switch on the gateway', async () => {
  const { page, context, errors } = await open('/settings/mesh');
  await page.getByRole('list', { name: 'Joining the mesh' }).waitFor();
  assert.deepEqual(await states(page), ['connect done', 'join now', 'lend later']);
  assert.match(await page.locator('[data-step="connect"]').innerText(), /Connected to Office edge/);
  const button = page.getByRole('link', { name: 'Open the switch on Office edge' });
  assert.equal(await button.getAttribute('href'), `${url}/manage/settings#cluster.enable`);
  assert.equal(await page.locator('a[data-opens]').count(), 1);
  assert.equal(await page.locator('[aria-current="step"]').count(), 1);
  assert.equal(await page.locator('[data-notice="mesh"]').count(), 0, 'the notice says what the steps say');
  await shot(page, 'steps-connected');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the rest of the page is in one closed fold', async () => {
  const { page, context } = await open('/settings/mesh');
  // The harness opens every fold (online-browser.ts).
  await page.evaluate(() => {
    localStorage.setItem('losos-check-folds-shipped', '1');
    localStorage.removeItem('losos-settings-folds');
  });
  await page.reload({ waitUntil: 'networkidle' });
  const details = page.getByTestId('mesh-details');
  const fold = details.getByRole('button', { name: /^Details/ });
  assert.equal(await fold.getAttribute('aria-expanded'), 'false');
  assert.equal(await page.getByTestId('joined-gateway').isVisible(), false);
  await fold.click();
  await page.getByTestId('joined-gateway').waitFor();
  assert.equal(await page.getByRole('switch', { name: 'Join the mesh' }).count(), 0, 'the steps and a greyed switch for one thing');
  await shot(page, 'steps-details');
  await context.close();
});

await check('a box with the name all boxes start with is named first', async () => {
  const { page, context } = await open('/settings/mesh', { settings: { hostName: 'losos' } });
  await target(page).waitFor();
  assert.equal(await target(page).getAttribute('href'), `${url}/manage/settings#hostName`);
  assert.match(await page.locator('[data-step="join"]').innerText(), /needs its own name/);
  await context.close();
});

await check('in the mesh, lending is next, and then all is done', async () => {
  const joined = await open('/settings/mesh', { settings: { clusterEnable: true } });
  await target(joined.page).waitFor();
  assert.deepEqual(await states(joined.page), ['connect done', 'join done', 'lend now']);
  assert.equal(await target(joined.page).getAttribute('href'), `${url}/manage/settings#cluster.shareCompute`);
  await joined.context.close();
  const lending = await open('/settings/mesh', { settings: { clusterEnable: true, shareCompute: true } });
  await lending.page.locator('[data-step]').first().waitFor();
  assert.deepEqual(await states(lending.page), ['connect done', 'join done', 'lend done']);
  assert.match(await lending.page.locator('[data-step="lend"]').innerText(), /from 23:00 to 07:00/);
  await shot(lending.page, 'steps-lending');
  await lending.context.close();
});

await check('a box that decides for itself keeps its switches', async () => {
  const { page, context } = await open('/settings/mesh', { joined: false });
  await page.getByRole('switch', { name: 'Join the mesh' }).waitFor({ state: 'attached' });
  assert.equal(await page.locator('[data-step]').count(), 0);
  await context.close();
});

await check('the steps fit a phone', async () => {
  const { page, context } = await open('/settings/mesh', { width: 390 });
  await target(page).waitFor();
  const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.equal(over, 0);
  await shot(page, 'steps-phone');
  await context.close();
});

await closeAll();
finish();
