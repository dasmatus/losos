/* The Machines page's images out of LosOS Cloud (machine-cloud-image.tsx,
 * use-image-copies.ts), over backend/src/http/vm_image_copy.rs: picking a
 * file, the word on who can read it, the copy's progress, and its end. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { Box, Fixture } from './machine-images-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

await check('an image picked in LosOS Cloud is sent by the box and then chosen for the machine', async () => {
  const box = new Box(browser, origin);
  const { page, errors } = await box.open();
  const dialog = await box.pick(page);
  const words = await dialog.innerText();
  assert.match(words, /operator can read it, and so can the owner of any box that runs the machine/);
  assert.deepEqual(box.asked, [], 'something was sent before the person agreed');
  await dialog.getByLabel('Name of the image').fill('Router at home');
  await dialog.getByLabel('Boots with UEFI').check();
  await dialog.getByRole('button', { name: 'Send a copy' }).click();
  await dialog.waitFor({ state: 'detached' });
  assert.deepEqual(box.asked, [['POST', { path: 'router.qcow2', name: 'Router at home', efi: true }]]);

  const row = page.getByTestId('machines-start').getByTestId('machines-cloud-copy');
  box.copy = Fixture.copy({ sent: 420 });
  await row.getByText('42%', { exact: false }).waitFor();
  box.uploads = [Fixture.upload('upl_1', 'Router at home')];
  box.copy = Fixture.copy({ sent: 1000, state: 'stored', upload_id: 'upl_1' });
  await row.waitFor({ state: 'detached' });
  await page.locator('[data-toast]').filter({ hasText: 'Image uploaded' }).waitFor();
  const system = page.getByTestId('machines-start').getByLabel('System');
  await system.locator('option', { hasText: 'Router at home' }).waitFor({ state: 'attached' });
  assert.equal(await system.inputValue(), 'upl_1');
  assert.deepEqual(box.asked.at(-1), ['DELETE', 'cp_1'], 'the ended copy was not dismissed');
  assert.deepEqual(errors, []);
  await page.context().close();
});

await check('only disk images the edge takes can be picked', async () => {
  const { page } = await new Box(browser, origin).open();
  await page.getByTestId('machines-images').getByRole('button', { name: 'From LosOS Cloud' }).click();
  const picker = page.getByRole('dialog');
  await picker.getByText('router.qcow2').waitFor();
  for (const name of ['huge.qcow2', 'letter.docx']) {
    await picker.getByText(name).click({ force: true });
    assert.equal(await picker.getByRole('button', { name: 'Use this' }).isDisabled(), true, `${name} could be picked`);
  }
  await page.context().close();
});

await check('a page opened during a copy shows it, and Stop calls it off', async () => {
  const box = new Box(browser, origin);
  box.copy = Fixture.copy({ sent: 100 });
  const { page } = await box.open();
  const row = page.getByTestId('machines-images').getByTestId('machines-cloud-copy');
  await row.getByText('10%', { exact: false }).waitFor();
  await row.getByRole('button', { name: 'Stop' }).click();
  await row.getByText('Stopping the copy of router').waitFor();
  assert.equal(await row.getByRole('button', { name: 'Stop' }).isDisabled(), true);
  box.copy = null;
  await row.waitFor({ state: 'detached' });
  assert.deepEqual(box.asked, [['DELETE', 'cp_1']]);
  await Bun.sleep(1500);
  assert.equal(await page.locator('[data-toast]').count(), 0, 'stopping it was told as a failure');
  await page.context().close();
});

await check('a refusal and a copy that failed are told in the box’s own words', async () => {
  const box = new Box(browser, origin);
  const { page } = await box.open();
  box.refusal = 'that file is not a QCOW2 disk image';
  const dialog = await box.pick(page);
  await dialog.getByLabel('Name of the image').fill('My router');
  await dialog.getByRole('button', { name: 'Send a copy' }).click();
  await page.locator('[data-toast]').filter({ hasText: 'that file is not a QCOW2 disk image' }).waitFor();
  assert.equal(await page.getByTestId('machines-cloud-copy').count(), 0);
  assert.equal(await dialog.getByLabel('Name of the image').inputValue(), 'My router', 'the refusal lost the name');
  box.refusal = null;
  await dialog.getByRole('button', { name: 'Send a copy' }).click();
  await page.getByTestId('machines-cloud-copy').waitFor();
  box.copy = Fixture.copy({ state: 'failed', error: 'the disk is over 512 GiB' });
  await page.locator('[data-toast]').filter({ hasText: 'the disk is over 512 GiB' }).waitFor();
  await page.context().close();
});

await check('a system picked during a copy stays picked when the copy lands', async () => {
  const box = new Box(browser, origin);
  box.uploads = [Fixture.upload('upl_0', 'Older')];
  const { page } = await box.open();
  await (await box.pick(page)).getByRole('button', { name: 'Send a copy' }).click();
  await page.getByTestId('machines-cloud-copy').waitFor();
  const system = page.getByTestId('machines-start').getByLabel('System');
  await system.selectOption('upl_0');
  box.uploads = [...box.uploads, Fixture.upload('upl_1', 'router')];
  box.copy = Fixture.copy({ sent: 1000, state: 'stored', upload_id: 'upl_1' });
  await system.locator('option', { hasText: 'router' }).waitFor({ state: 'attached' });
  await Bun.sleep(300);
  assert.equal(await system.inputValue(), 'upl_0', 'the copy changed what the person had picked');
  await page.context().close();
});

await check('once a copy is asked for, only Stop takes it back', async () => {
  const box = new Box(browser, origin);
  const { page } = await box.open();
  const dialog = await box.pick(page);
  let answer = () => {};
  box.slow = new Promise((resolve) => (answer = resolve));
  await dialog.getByRole('button', { name: 'Send a copy' }).click();
  assert.equal(await dialog.getByRole('button', { name: 'Cancel' }).isDisabled(), true);
  await page.keyboard.press('Escape');
  await Bun.sleep(300);
  assert.equal(await dialog.isVisible(), true, 'Escape closed it as if nothing were sent');
  answer();
  await dialog.waitFor({ state: 'detached' });
  await page.getByTestId('machines-cloud-copy').getByRole('button', { name: 'Stop' }).waitFor();
  await page.context().close();
});

await check('a copy another page put away is no failure here, and the list is read again', async () => {
  const box = new Box(browser, origin);
  box.down = 1;
  box.copy = Fixture.copy({ sent: 100 });
  const { page } = await box.open();
  const row = page.getByTestId('machines-images').getByTestId('machines-cloud-copy');
  await row.waitFor();
  box.uploads = [Fixture.upload('upl_1', 'router')];
  box.copy = null;
  await row.waitFor({ state: 'detached' });
  await page.getByTestId('machines-images').getByText('router', { exact: true }).waitFor();
  assert.equal(await page.locator('[data-toast]').filter({ hasText: 'The image was not copied' }).count(), 0);
  await page.context().close();
});

await check('another person’s copy never picks the system, and its end is told once', async () => {
  const box = new Box(browser, origin);
  const { page } = await box.open();
  await (await box.pick(page)).getByRole('button', { name: 'Send a copy' }).click();
  await page.getByTestId('machines-cloud-copy').waitFor();
  box.copy = Fixture.copy({ state: 'failed', error: 'mine broke off' });
  await page.locator('[data-toast]').filter({ hasText: 'mine broke off' }).waitFor();
  box.viewer = true;
  box.refusal = 'another image is being copied';
  box.copy = Fixture.copy({ id: 'cp_2', name: 'theirs', sent: 100 });
  const dialog = await box.pick(page);
  await dialog.getByRole('button', { name: 'Send a copy' }).click();
  await page.getByTestId('machines-images').getByTestId('machines-cloud-copy').waitFor();
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  box.refusal = null;
  box.uploads = [Fixture.upload('upl_2', 'theirs')];
  box.copy = Fixture.copy({ id: 'cp_2', name: 'theirs', sent: 1000, state: 'stored', upload_id: 'upl_2' });
  const system = page.getByTestId('machines-start').getByLabel('System');
  await system.locator('option', { hasText: 'theirs' }).waitFor({ state: 'attached' });
  await Bun.sleep(4000);
  assert.equal(await system.inputValue(), 'losos', 'somebody else’s image was picked');
  assert.equal(await page.locator('[data-toast]').filter({ hasText: 'Image uploaded' }).count(), 1);
  await page.context().close();
});

await check('a box without LosOS Cloud has no button for it', async () => {
  const { page } = await new Box(browser, origin, false).open();
  await page.waitForLoadState('networkidle');
  assert.equal(await page.getByRole('button', { name: 'From LosOS Cloud' }).count(), 0);
  await page.context().close();
});

await browser.close();
await closeServer();
finish();
