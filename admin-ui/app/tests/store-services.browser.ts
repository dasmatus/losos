/* Store: services for the whole box, and the one dialog that adds them. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { openStore, rowOf } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

await check('each kind of service has its own page', async () => {
  for (const [view, name] of [['automation', 'Home Assistant'], ['files', 'DocuSeal'], ['media', 'Jellyfin']] as const) {
    const { page, clean } = await openStore(ground, { view });
    await rowOf(page, name).waitFor();
    assert.equal(await page.getByTestId('store-item').count(), 1, `${view}: only its own`);
    await clean();
  }
  const { page, clean } = await openStore(ground, { view: 'services' });
  await rowOf(page, 'DocuSeal').waitFor();
  assert.equal(await page.getByTestId('store-item').count(), 3, 'all of them');
  assert.equal(await page.getByTestId('store-list-from').getAttribute('href'), 'https://awesome-selfhosted.net');
  await clean();
});

await check('the author of a service is a link to their account, on a phone too', async () => {
  const { page, clean } = await openStore(ground, { view: 'services' });
  const author = rowOf(page, 'DocuSeal').getByTestId('store-author');
  await author.waitFor();
  assert.equal(await author.getAttribute('href'), 'https://github.com/docusealco');
  assert.equal(await author.textContent(), 'docusealco');
  await page.setViewportSize({ width: 390, height: 844 });
  assert.ok(await author.isVisible(), 'the credit stays');
  assert.ok(await rowOf(page, 'DocuSeal').getByTestId('store-install').isVisible(), 'and so does the button');
  await clean();
});

await check('all services together stand under a heading per category', async () => {
  const { page, clean } = await openStore(ground, { view: 'services' });
  await rowOf(page, 'DocuSeal').waitFor();
  const rows = page.locator('[data-testid="store-group"], [data-testid="store-item"]');
  const read = await rows.evaluateAll((all) =>
    all.map((row) => row.getAttribute('data-item-id') ?? row.textContent?.trim()),
  );
  assert.deepEqual(read, [
    'Media', 'service-jellyfin', 'Files and documents', 'service-docuseal', 'Automation', 'service-home-assistant',
  ]);
  await clean();
  const media = await openStore(ground, { view: 'media' });
  await rowOf(media.page, 'Jellyfin').waitFor();
  assert.equal(await media.page.getByTestId('store-group').count(), 0, 'one category needs no heading');
  await media.clean();
});

await check('a service has a name the box takes, and its settings travel with it', async () => {
  const { page, sent, clean } = await openStore(ground, { view: 'services' });
  await rowOf(page, 'DocuSeal').getByTestId('store-install').click();
  const name = page.getByTestId('store-service-name');
  const confirm = page.getByTestId('store-service-confirm');
  // The name is filled in just after the dialog is drawn.
  await page.locator('[data-testid="store-service-name"][value="docuseal"]').waitFor();
  for (const wrong of ['', '1sync', 'sync-']) {
    await name.fill(wrong);
    assert.equal(await name.getAttribute('aria-invalid'), 'true', `"${wrong}" is refused`);
    assert.ok(await confirm.isDisabled(), `"${wrong}" cannot be sent`);
  }
  await name.fill('MySync');
  assert.equal(await name.inputValue(), 'mysync', 'lowercased');
  await page.getByTestId('store-service-config-add').click();
  await page.getByTestId('store-service-config-key').fill('port');
  await page.getByTestId('store-service-config-value').fill('8080');
  await confirm.click();
  await rowOf(page, 'DocuSeal').getByTestId('store-remove').waitFor();
  assert.equal(sent.length, 1);
  assert.equal(sent[0]?.target, 'box');
  assert.deepEqual(sent[0]?.values, { port: 8080, release: 'mysync' });
  await clean();
});

await check('the account it runs as: the owner\'s, or one that is open', async () => {
  const { page, sent, clean } = await openStore(ground, { view: 'services' });
  await rowOf(page, 'DocuSeal').getByTestId('store-install').click();
  const account = (name: string) => page.getByTestId('store-service-run-as').locator(`[data-run-as="${name}"]`);
  assert.equal(await account('notshared').getAttribute('aria-checked'), 'true', 'the owner\'s by default');
  assert.ok(await account('kindashared').isDisabled(), 'a closed one is not offered');
  await account('shared').click();
  await page.getByTestId('store-service-confirm').click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  assert.equal(sent[0]?.runAs, 'shared');
  await clean();
});

await browser.close();
await close();
finish();
