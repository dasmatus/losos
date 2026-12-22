/* Store: what the box says when it refuses an install is shown, and the
 * dialog stays open for another try. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { openStore, rowOf } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

await check('a refusal names its reason and keeps the dialog', async () => {
  const sentence = 'a service runs as shared only while this box shares its storage in a mesh';
  const { page, clean } = await openStore(ground, {
    view: 'services',
    refuse: { status: 409, body: { error: sentence, reason: 'sharedSideOff' } },
  });
  await rowOf(page, 'Syncthing').getByTestId('store-install').click();
  await page.getByTestId('store-service-confirm').click();
  await page.getByText(sentence).first().waitFor();
  assert.ok(await page.getByTestId('store-service-dialog').isVisible(), 'the dialog stays open');
  assert.ok(!(await page.getByTestId('store-service-confirm').isDisabled()), 'and can be sent again');
  await clean();
});

await browser.close();
await close();
finish();
