/* A box links from a greyed switch to that option on the gateway's page
 * (src/screens/settings/held-link.tsx): its fold is open, its row is in view
 * and marked, and it can be changed there, also after signing in. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const key = 'a'.repeat(64);
const document = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();
const options = document.options
  .filter((option: { managed?: boolean }) => option.managed === true)
  .map((option: object) => ({ ...option, set: null, decided: false, mixed: false }));

async function open(hash: string) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 700 }, locale: 'en-US' });
  const page = await context.newPage();
  await page.route('**/manage/api/**', (route) => {
    const fleet = new URL(route.request().url()).pathname === '/manage/api/fleet';
    const body = fleet ? { options, boxes: [{ id: 'office-box', state: 'inStep', message: null, own: false }] } : { boxes: [] };
    return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
  });
  await page.addInitScript((token) => window.sessionStorage.setItem('losos-token', token), key);
  await page.goto(`${origin}/manage/settings${hash}`, { waitUntil: 'networkidle' });
  return { page, context };
}

console.log('admin-ui links to one option of the gateway');

for (const [option, title] of [['cluster.enable', 'Join the mesh'], ['sharingLocally', null], ['mail.enable', null]] as const) {
  await check(`#${option} shows its row, in view and marked`, async () => {
    const { page, context } = await open(`#${option}`);
    const row = page.locator(`[data-option="${option}"]`);
    await row.waitFor({ state: 'visible' });
    await page.waitForFunction((name) => {
      const box = window.document.querySelector(`[data-option="${name}"]`)?.getBoundingClientRect();
      return box !== undefined && box.top >= 0 && box.bottom <= window.innerHeight;
    }, option);
    assert.equal(await row.getAttribute('data-linked'), 'yes');
    assert.equal(await page.locator('[data-linked]').count(), 1);
    if (title !== null) assert.match(await row.innerText(), new RegExp(title));
    assert.equal(await row.getByRole('switch').isDisabled(), false);
    await context.close();
  });
}

await check('the page without a link marks no row', async () => {
  const { page, context } = await open('');
  await page.locator('main [data-fold]').first().waitFor();
  assert.equal(await page.locator('[data-linked]').count(), 0);
  await context.close();
});

await browser.close();
await close();
finish();
