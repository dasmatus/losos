/* Store: add-ons for assistants. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { openStore, rowOf } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

await check('the list has a name, a publisher and Install in every row', async () => {
  const { page, clean } = await openStore(ground, { view: 'mcp' });
  const row = rowOf(page, 'github');
  await row.waitFor();
  assert.equal(await page.getByTestId('store-item').count(), 3);
  assert.match(await row.innerText(), /Search repositories, read issues/);
  assert.match(await row.innerText(), /Model Context Protocol/);
  assert.equal(await row.getByRole('img', { name: 'Verified' }).count(), 1);
  await clean();
});

await check('an add-on goes to the assistant that was picked', async () => {
  const { page, sent, clean } = await openStore(ground, { view: 'mcp' });
  await rowOf(page, 'github').getByTestId('store-install').click();
  const dialog = page.getByTestId('store-install-dialog');
  const place = dialog.getByTestId('store-install-place');
  assert.deepEqual(await place.locator('option').allInnerTexts(), ['Loso', 'Helper', 'Every assistant on this box']);
  await place.selectOption('helper');
  await dialog.getByTestId('store-install-confirm').click();
  await rowOf(page, 'github').getByTestId('store-remove').waitFor();
  assert.deepEqual(sent, [{ itemId: 'mcp-github', target: 'assistant', assistantSlug: 'helper' }]);
  await clean();
});

await check('or to every assistant, and an assistant that has it is not offered again', async () => {
  const { page, sent, clean } = await openStore(ground, { view: 'mcp' });
  await rowOf(page, 'filesystem').getByTestId('store-install').click();
  const place = page.getByTestId('store-install-place');
  assert.deepEqual(await place.locator('option').allInnerTexts(), ['Helper', 'Every assistant on this box']);
  await place.selectOption({ label: 'Every assistant on this box' });
  await page.getByTestId('store-install-confirm').click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  assert.deepEqual(sent, [{ itemId: 'mcp-filesystem', target: 'box' }]);
  await clean();
});

await check('Remove takes it off the assistant', async () => {
  const { page, hits, clean } = await openStore(ground, { view: 'mcp' });
  await rowOf(page, 'filesystem').getByTestId('store-remove').click();
  await rowOf(page, 'filesystem').getByTestId('store-remove').waitFor({ state: 'detached' });
  assert.ok(hits.includes('DELETE /api/store/installed/installed-1'));
  await clean();
});

await check('a box whose assistants cannot be read still offers its own', async () => {
  const { page, clean } = await openStore(ground, { view: 'mcp', tag: {} });
  await rowOf(page, 'github').getByTestId('store-install').click();
  assert.equal(await page.getByTestId('store-install-place').locator('option').first().innerText(), 'LosOS Tag');
  await clean();
});

await browser.close();
await close();
finish();
