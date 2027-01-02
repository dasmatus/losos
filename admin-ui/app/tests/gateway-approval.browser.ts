/* The page a box shows when its edge gateway asks who is there
 * (src/screens/gateway-approval.tsx).
 *
 * What is checked: it asks first, then goes back to the gateway with the
 * approval; it says when a second step is missing; and with nothing asked, or
 * on a box that joined no gateway, it has no button. */

import assert from './assert.ts';
import { runner } from './harness.ts';
import { closeAll, open, url } from './joined-box.ts';

const { check, finish } = runner();
const ask = 'k'.repeat(43);
const back = `${url}/manage/#box/${ask}/0/eva`;

async function asked(status: number, body: object) {
  const opened = await open('/');
  const { page } = opened;
  const sent: unknown[] = [];
  await page.route(`${url}/**`, (route) => route.fulfill({ contentType: 'text/html', body: '<title>gateway</title>' }));
  await page.route('**/api/edge/approval', (route) => {
    sent.push(JSON.parse(route.request().postData() ?? 'null'));
    return route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
  });
  await page.goto(`${new URL(page.url()).origin}/gateway#${ask}`, { waitUntil: 'networkidle' });
  return { ...opened, sent };
}

console.log('admin-ui gateway approval checks');

await check('the box asks first, then goes back to the gateway', async () => {
  const { page, context, errors, sent } = await asked(200, { url: back });
  const main = page.locator('[data-gateway-approval]');
  await main.getByText('Tell Office edge that you are eva?').waitFor();
  assert.deepEqual(sent, []);
  await main.getByRole('button', { name: 'Continue' }).click();
  await page.waitForURL(back);
  assert.deepEqual(sent, [{ ask }]);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a missing second step is explained, with the way to add one', async () => {
  const { page, context } = await asked(409, { error: 'no', code: 'secondStep' });
  await page.getByRole('button', { name: 'Continue' }).click();
  const alert = page.getByRole('alert').filter({ hasText: 'no passkey or authenticator app' });
  await alert.waitFor();
  assert.equal(await alert.getByRole('link', { name: 'Your account' }).getAttribute('href'), '/settings/account');
  await context.close();
});

await check('there is nothing to confirm when no gateway asked', async () => {
  for (const [path, joined] of [['/gateway', true], [`/gateway#${ask}`, false]] as const) {
    const { page, context } = await open(path, { joined });
    await page.getByRole('heading', { name: 'Sign in to the edge gateway' }).waitFor();
    assert.equal(await page.locator('[data-gateway-approval]').count(), 0, path);
    await context.close();
  }
});

await closeAll();
finish();
