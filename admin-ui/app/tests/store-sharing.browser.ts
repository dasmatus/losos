/* Store: sharing a config of this box, and opening one that was handed over. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { member, openStore } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

await check('a signed link: made, copied whole, listed and taken back', async () => {
  const { page, clean } = await openStore(ground, { view: 'sharing' });
  await page.getByTestId('store-empty').waitFor();
  await page.getByTestId('store-share-new').click();
  const config = page.getByTestId('store-share-config');
  await config.waitFor();
  assert.deepEqual((await config.locator('option').allInnerTexts()).slice(0, 2), ['Loso', 'Helper']);
  await page.getByTestId('store-share-expiry').selectOption('month');
  await page.getByTestId('store-share-create').click();
  const value = page.getByTestId('store-share-value');
  await value.waitFor();
  const link = await value.innerText();
  assert.ok(link.startsWith(origin), `a whole address: ${link}`);
  const dialog = page.getByTestId('store-share-dialog');
  await dialog.getByRole('button', { name: 'Close' }).last().click();

  const row = page.getByTestId('store-share');
  await row.waitFor();
  await page.getByTestId('store-share-open').click();
  await page.getByTestId('store-share-paste').fill(link);
  await page.getByTestId('store-share-read').click();
  await page.getByTestId('store-share-open-dialog').getByTestId('store-share-facts').waitFor();
  await page.keyboard.press('Escape');
  await row.getByTestId('store-share-revoke').click();
  await page.getByTestId('store-empty').waitFor();
  await clean();
});

await check('a repository: an address that is none is refused before anything is sent', async () => {
  const { page, hits, clean } = await openStore(ground, { view: 'sharing' });
  await page.getByTestId('store-share-new').click();
  await page.getByTestId('store-share-mode').getByRole('radio', { name: /repository/i }).click();
  const repo = page.getByTestId('store-share-repo');
  const create = page.getByTestId('store-share-create');
  assert.ok(await create.isDisabled(), 'nothing to send yet');
  await repo.fill('not a repository');
  assert.equal(await repo.getAttribute('aria-invalid'), 'true');
  assert.ok(await create.isDisabled());
  assert.ok(!hits.some((hit) => hit.startsWith('POST')));
  await repo.fill('https://git.example.org/matus/loso-config.git');
  await create.click();
  assert.equal(await page.getByTestId('store-share-value').innerText(), 'https://git.example.org/matus/loso-config.git');
  await clean();
});

await check('what is not a share, and one the box does not know, are said', async () => {
  const { page, clean } = await openStore(ground, { view: 'sharing' });
  await page.getByTestId('store-share-open').click();
  const paste = page.getByTestId('store-share-paste');
  await paste.fill('https://example.org/not-a-share');
  await page.getByTestId('store-share-read').click();
  assert.equal(await paste.getAttribute('aria-invalid'), 'true');
  await paste.fill('share-nobody-made');
  await page.getByTestId('store-share-read').click();
  await page.getByText('no such share: share-nobody-made').waitFor();
  await clean();
});

await check('a box with nothing to share says so; a member can open but not share', async () => {
  const bare = await openStore(ground, { view: 'sharing', tag: { assistants: [], skills: [], areas: [] } });
  await bare.page.getByTestId('store-share-new').click();
  await bare.page.getByTestId('store-share-empty').waitFor();
  await bare.clean();
  const theirs = await openStore(ground, { view: 'sharing', me: member() });
  assert.equal(await theirs.page.getByTestId('store-share-new').count(), 0);
  assert.equal(await theirs.page.getByTestId('store-share-open').count(), 1);
  await theirs.clean();
});

await browser.close();
await close();
finish();
