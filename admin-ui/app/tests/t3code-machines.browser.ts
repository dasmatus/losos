/* The T3 Code group on the Machines page (screens/settings/t3code-*.tsx)
 * over GET /api/t3code: what each machine shows, the code that signs one
 * in, the disks left behind, and who sees none of it. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { Fixture, T3CodeBox } from './t3code-box.ts';
import type { Page } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const group = (page: Page) => page.getByTestId('t3code');
const machine = (page: Page, number: number) => page.getByTestId(`t3code-machine-${number}`);

await check('a machine that waits shows its code and the sign-in, then that it is connected', async () => {
  const box = new T3CodeBox(Fixture.view());
  const page = await box.open(browser, origin);
  const row = machine(page, 1);
  await row.getByText('Waiting for sign-in').waitFor();
  const code = row.getByLabel('Sign-in code');
  assert.equal(await code.innerText(), Fixture.signIn().code);
  assert.equal(await code.getAttribute('data-private'), '', 'presentation mode would show the code');
  const link = row.getByRole('link', { name: 'Open sign-in' });
  assert.equal(await link.getAttribute('href'), Fixture.signIn().url);
  assert.equal(await link.getAttribute('target'), '_blank');
  assert.equal(await link.getAttribute('rel'), 'noopener noreferrer');
  await row.getByRole('button', { name: 'Copy' }).click();
  await page.locator('[data-toast]').filter({ hasText: 'Code copied' }).waitFor();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), Fixture.signIn().code);

  box.answer(Fixture.view({ machines: [Fixture.machine(1, 'ready')] }));
  await row.getByText('Connected').waitFor();
  assert.equal(await row.getByLabel('Sign-in code').count(), 0);
  const asked = box.asks();
  await Bun.sleep(5000);
  assert.equal(box.asks(), asked, 'the page went on asking with nothing about to change');
  await box.done(page);
});

await check('a hidden page asks nothing, and asks again once it is seen', async () => {
  const box = new T3CodeBox(Fixture.view());
  const page = await box.open(browser, origin);
  await machine(page, 1).waitFor();
  const see = (hidden: boolean) =>
    page.evaluate((value) => {
      Object.defineProperty(document, 'hidden', { configurable: true, get: () => value });
      document.dispatchEvent(new Event('visibilitychange'));
    }, hidden);
  await see(true);
  const asked = box.asks();
  await Bun.sleep(5000);
  assert.equal(box.asks(), asked, 'a hidden page went on asking');
  box.answer(Fixture.view({ machines: [Fixture.machine(1, 'ready')] }));
  await see(false);
  await machine(page, 1).getByText('Connected').waitFor();
  await box.done(page);
});

await check('starting, failed and unavailable each say so, with what went wrong', async () => {
  const problem = 'qemu: could not access KVM';
  const box = new T3CodeBox(
    Fixture.view({
      machines: [Fixture.machine(1, 'starting'), Fixture.machine(2, 'failed', { problem }), Fixture.machine(3, 'unavailable')],
    }),
  );
  const page = await box.open(browser, origin);
  await machine(page, 1).getByText('Starting').waitFor();
  await machine(page, 2).getByText('Failed').waitFor();
  await machine(page, 2).getByText(problem).waitFor();
  await machine(page, 3).getByText('Unavailable').waitFor();
  assert.equal(await group(page).getByRole('link').count(), 0);
  await box.done(page);
});

await check('a failed and an unavailable machine are asked about until they are back', async () => {
  for (const state of ['failed', 'unavailable']) {
    const box = new T3CodeBox(Fixture.view({ machines: [Fixture.machine(1, state)] }));
    const page = await box.open(browser, origin);
    await machine(page, 1).waitFor();
    box.answer(Fixture.view({ machines: [Fixture.machine(1, 'ready')] }));
    await machine(page, 1).getByText('Connected').waitFor();
    await box.done(page);
  }
});

await check('an address that is not the T3 sign-in is not linked', async () => {
  for (const url of ['https://accounts.t3.codes.evil.example/device', 'javascript:alert(1)', 'http://accounts.t3.codes/device']) {
    const box = new T3CodeBox(Fixture.view({ machines: [Fixture.waiting(1, url)] }));
    const page = await box.open(browser, origin);
    await machine(page, 1).getByLabel('Sign-in code').waitFor();
    assert.equal(await group(page).getByRole('link').count(), 0, `${url} was linked`);
    await box.done(page);
  }
});

await check('a box that cannot start them says why and leads to where that changes', async () => {
  const cases: [string, boolean, string, string][] = [
    ['sharing', false, 'shares its disk', '/settings/market'],
    ['sharing', true, 'may host virtual machines', '/settings/advanced'],
    ['mesh', true, 'is in a mesh', '/mesh'],
  ];
  for (const [blocked, sharingMyStorage, words, href] of cases) {
    const box = new T3CodeBox(Fixture.view({ blocked, machines: [Fixture.machine(1, 'starting')] }));
    box.set({ hostName: 'kitchen', sharingMyStorage });
    const page = await box.open(browser, origin);
    const row = page.getByTestId('t3code-blocked');
    await row.getByText(words).waitFor();
    assert.equal(await row.getByRole('link').getAttribute('href'), href);
    assert.equal(await machine(page, 1).count(), 0);
    await box.done(page);
  }
});

await check('a disk left behind is deleted only once the person agrees', async () => {
  const box = new T3CodeBox(Fixture.view({ kept: [3] }));
  const page = await box.open(browser, origin);
  const row = page.getByTestId('t3code-kept-3');
  const dialog = page.getByRole('dialog').filter({ hasText: 'Delete the disk of machine 3?' });
  await row.getByRole('button', { name: 'Delete the disk of machine 3' }).click();
  await dialog.getByText('Everything on that machine\'s disk is lost').waitFor();
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await dialog.waitFor({ state: 'hidden' });
  assert.deepEqual(box.removals(), []);
  await row.getByRole('button', { name: 'Delete the disk of machine 3' }).click();
  await dialog.getByRole('button', { name: 'Delete disk' }).click();
  await row.waitFor({ state: 'detached' });
  assert.deepEqual(box.removals(), [{ number: 3 }]);
  await box.done(page);
});

await check('with the feature off, the disks it left can still be deleted', async () => {
  const box = new T3CodeBox(Fixture.view({ enabled: false, machines: [], kept: [1] }));
  const page = await box.open(browser, origin);
  const row = page.getByTestId('t3code-kept-1');
  await row.waitFor();
  assert.equal(await group(page).getByLabel('Number of machines').count(), 0);
  await row.getByRole('button', { name: 'Delete the disk of machine 1' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Delete disk' }).click();
  await group(page).waitFor({ state: 'detached' });
  assert.deepEqual(box.removals(), [{ number: 1 }]);
  await box.done(page);
});

await check('the number of machines is one line of the settings, up to 16', async () => {
  const box = new T3CodeBox(Fixture.view());
  const page = await box.open(browser, origin);
  const field = group(page).getByLabel('Number of machines');
  assert.equal(await field.inputValue(), '1');
  await group(page).getByText('links up to 3 machines').waitFor({ state: 'attached' });
  const apply = page.getByRole('button', { name: 'Apply', exact: true });
  await field.fill('17');
  await field.press('Enter');
  await apply.waitFor();
  assert.equal(await apply.isDisabled(), true, '17 machines could be applied');
  await field.fill('2');
  await field.press('Enter');
  await apply.click();
  await page.getByText('Applying your changes').first().waitFor();
  assert.ok(box.applies()[0]?.includes('losos.t3code.machines = 2;'), box.applies()[0] ?? 'nothing was applied');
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
    const page = await box.open(browser, origin);
    await machine(page, 1).getByLabel('Sign-in code').waitFor();
    await box.done(page);
  }
});

await browser.close();
await closeServer();
finish();
