/* Back pressed while the first password is on its way to the box: the answer
 * carries the spare key, which is shown once, so the setup has to keep it
 * whatever step is on screen when it arrives. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { trustedState } from './setup-state.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const spare = '7c'.repeat(32);
const json = (route: Route, body: unknown) => route.fulfill({ json: body });

/** An unclaimed box whose answer to the claim waits for `answer`. */
async function unclaimed(): Promise<{ page: Page; answer: () => void }> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const sent = Promise.withResolvers<void>();
  await page.route('**/api/**', (route) => json(route, {}));
  await page.route('**/setup/state.json', (route) => json(route, trustedState()));
  await page.route('**/api/setup/claim', async (route) => {
    if (route.request().method() !== 'POST') return json(route, { claimed: false, ready: true, waitingFor: null });
    await sent.promise;
    return json(route, { claimed: true, user: 'notshared', login: 'matus', token: spare });
  });
  await page.goto(`${origin}/`, { waitUntil: 'networkidle' });
  return { page, answer: sent.resolve };
}

await check('Back during the claim keeps the spare key', async () => {
  const { page, answer } = await unclaimed();
  await page.getByRole('button', { name: 'Stay unencrypted' }).click();
  await page.locator('input[name="username"]').fill('matus');
  await page.locator('input[name="new-password"]').fill('Quiet-river-stone-4');
  await page.locator('input[name="confirm-password"]').fill('Quiet-river-stone-4');
  const claim = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/claim'));
  await page.getByRole('button', { name: 'Set the password' }).click();
  await claim;
  await page.getByRole('button', { name: 'Back' }).click();
  answer();
  await page.getByRole('heading', { name: 'Trust this box' }).waitFor();
  await page.getByRole('button', { name: 'Stay unencrypted' }).click();
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByText(spare).first().waitFor({ timeout: 5000 });
  assert.equal(await page.getByRole('heading', { name: 'Keep the spare key' }).count(), 1);
  await page.close();
});

await browser.close();
close();
finish();
