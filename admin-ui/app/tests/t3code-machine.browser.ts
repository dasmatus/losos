/* The T3 Code group on the Machines page (screens/settings/t3code-*.tsx)
 * over GET /api/t3code: how the box's machine stands, what it still needs,
 * the disk it leaves, and who sees none of it. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { Fixture, T3CodeBox } from './t3code-box.ts';
import type { Page } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const group = (page: Page) => page.getByTestId('t3code');
const machine = (page: Page) => page.getByTestId('t3code-machine');

await check('starting, failed, unavailable and ready each say so, and it is asked about until it is ready', async () => {
  const problem = 'qemu: could not access KVM';
  const box = new T3CodeBox(Fixture.view('starting'));
  box.answerEdge(Fixture.edge('ready'));
  const page = await box.open(browser, origin);
  await machine(page).getByText('Starting').waitFor();
  box.answer(Fixture.view('failed', { problem }));
  await machine(page).getByText('Failed').waitFor();
  await machine(page).getByText(problem).waitFor();
  box.answer(Fixture.view('unavailable'));
  await machine(page).getByText('Unavailable').waitFor();
  box.answer(Fixture.view());
  await machine(page).getByText('Ready').waitFor();
  const asked = box.asks();
  await Bun.sleep(5000);
  assert.equal(box.asks(), asked, 'the page went on asking as often with nothing about to change');
  await box.done(page);
});

await check('a hidden page asks nothing, and asks again once it is seen', async () => {
  const box = new T3CodeBox(Fixture.view('starting'));
  const page = await box.open(browser, origin);
  await machine(page).waitFor();
  const see = (hidden: boolean) =>
    page.evaluate((value) => {
      Object.defineProperty(document, 'hidden', { configurable: true, get: () => value });
      document.dispatchEvent(new Event('visibilitychange'));
    }, hidden);
  await see(true);
  const asked = box.asks();
  await Bun.sleep(5000);
  assert.equal(box.asks(), asked, 'a hidden page went on asking');
  box.answer(Fixture.view());
  await see(false);
  await machine(page).getByText('Ready').waitFor();
  await box.done(page);
});

await check('a box that cannot start it says why and leads to where that changes', async () => {
  const cases: [string, boolean, string, string][] = [
    ['sharing', false, 'shares its disk', '/settings/market'],
    ['sharing', true, 'may host virtual machines', '/settings/advanced'],
    ['mesh', true, 'is in a mesh', '/mesh'],
  ];
  for (const [blocked, sharingMyStorage, words, href] of cases) {
    const box = new T3CodeBox(Fixture.blocked(blocked));
    box.set({ hostName: 'kitchen', sharingMyStorage });
    const page = await box.open(browser, origin);
    const row = page.getByTestId('t3code-blocked');
    await row.getByText(words).waitFor();
    assert.equal(await row.getByRole('link').getAttribute('href'), href);
    assert.equal(await machine(page).count(), 0);
    await box.done(page);
  }
});

await check('the disk it left is deleted only once the person agrees', async () => {
  const box = new T3CodeBox(Fixture.kept());
  const page = await box.open(browser, origin);
  const remove = page.getByTestId('t3code-kept').getByRole('button', { name: 'Delete the disk of the T3 Code machine' });
  const dialog = page.getByRole('dialog').filter({ hasText: 'Delete the disk of the T3 Code machine?' });
  await remove.click();
  await dialog.getByText('Everything on that machine\'s disk is lost').waitFor();
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await dialog.waitFor({ state: 'hidden' });
  assert.equal(box.removals(), 0);
  await remove.click();
  await dialog.getByRole('button', { name: 'Delete disk' }).click();
  await group(page).waitFor({ state: 'detached' });
  assert.equal(box.removals(), 1);
  await box.done(page);
});

await check('it is not drawn while the feature is off or for someone who may not see it', async () => {
  for (const [status, view] of [[200, { enabled: false }], [403, { error: 'administrators only' }], [404, { error: 'no such route' }]] as const) {
    const box = new T3CodeBox(view, status);
    const page = await box.open(browser, origin);
    await page.getByTestId('machines-unavailable').waitFor();
    await page.waitForLoadState('networkidle');
    assert.ok(box.asks() > 0);
    assert.equal(await group(page).count(), 0, `drawn on ${status}`);
    assert.equal(await page.locator('[data-toast]').count(), 0);
    await box.done(page);
  }
});

await check('it is drawn whatever the market part of the page does', async () => {
  const answers = [null, { status: 502, body: { error: 'bad gateway' } }, { status: 200, body: { available: false, reason: 'noOfficialEdge' } }];
  for (const market of answers) {
    const box = new T3CodeBox(Fixture.view());
    box.sell(market);
    box.answerEdge(Fixture.waiting());
    const page = await box.open(browser, origin);
    await group(page).getByLabel('Sign-in code').waitFor();
    await box.done(page);
  }
});

await browser.close();
await closeServer();
finish();
