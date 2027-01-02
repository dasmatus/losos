/* The first-time setup of an edge gateway (src/manage/setup/).
 *
 * What is checked: a gateway with no administrator opens the setup; a wrong
 * code goes no further; the code in a link is typed in and taken out of the
 * address; all five steps lead into the gateway's page; the manage key is in
 * a form a password manager can save, under a name of its own; a gateway set
 * up by somebody else says so; and the manage key still opens the page. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

enum Gateway {
  Code = 'ABCD-2345',
  Name = 'eva',
  Password = 'correct-Horse-battery-9',
}
const key = 'a1'.repeat(32);
const token = 'c'.repeat(64);
const app = { secret: 'JBSWY3DPEHPK3PXP', uri: 'otpauth://totp/office:eva?secret=JBSWY3DPEHPK3PXP&issuer=LosOS' };

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open(path: string, { taken = false, width = 1280 } = {}) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, locale: 'en-US', reducedMotion: 'reduce' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  page.on('console', (line) => {
    if (/Content Security Policy/.test(line.text())) errors.push(line.text());
  });
  await page.route('**/manage/api/**', (route) => {
    const request = route.request();
    const what = `${request.method()} ${new URL(request.url()).pathname.replace('/manage/api/', '')}`;
    const body = JSON.parse(request.postData() ?? 'null');
    const auth = request.headers()['authorization'] ?? '';
    if (what === 'GET sign-in') return json(route, 200, { named: false, setup: true });
    if (what.startsWith('POST setup')) {
      if (body.code.replace('-', '').toUpperCase() !== Gateway.Code.replace('-', '')) return json(route, 403, { error: 'wrong code' });
      if (what === 'POST setup/code') return route.fulfill({ status: 204 });
      if (taken) return json(route, 409, { error: 'the gateway is set up' });
      assert.deepEqual([body.name, body.password], [Gateway.Name, Gateway.Password]);
      return json(route, 200, { ticket: 't', app, key });
    }
    if (what === 'POST sign-in/code') {
      if (body.code !== '123456') return json(route, 403, { error: 'wrong' });
      return json(route, 200, { name: Gateway.Name, token });
    }
    if (auth !== `Bearer ${token}` && auth !== `Bearer ${key}`) return json(route, 401, {});
    if (what === 'GET boxes') return json(route, 200, { boxes: [{ id: 'hall', hostname: 'hall', seenAgoSecs: 3, managed: false }] });
    if (what === 'GET fleet') return json(route, 200, { options: [], boxes: [] });
    return json(route, 404, { error: 'no such route' });
  });
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, context, errors };
}

const step = (page: Page, name: RegExp) => page.getByRole('heading', { name, level: 1 }).waitFor();
const next = (page: Page) => page.getByRole('button', { name: 'Continue' }).click();

async function nameAdmin(page: Page): Promise<void> {
  await next(page);
  await step(page, /Who runs this gateway/);
  await page.locator('[name=username]').fill(Gateway.Name);
  await page.locator('[name=new-password]').fill(Gateway.Password);
  await page.locator('[name=confirm-password]').fill(Gateway.Password);
  await next(page);
}

console.log('admin-ui gateway setup checks');

await check('a wrong code goes no further', async () => {
  const { page, context, errors } = await open('/manage/');
  await step(page, /Type the code/);
  await page.getByLabel('Setup code').fill('ZZZZ-9999');
  await next(page);
  await page.getByRole('alert').filter({ hasText: 'That is not the code' }).waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the five steps lead from the code to the gateway page', async () => {
  const { page, context, errors } = await open(`/manage/#code=${Gateway.Code}`);
  await step(page, /Type the code/);
  assert.equal(await page.getByLabel('Setup code').inputValue(), Gateway.Code);
  assert.equal(new URL(page.url()).hash, '', 'the code stays in the address');
  await nameAdmin(page);

  await step(page, /authenticator app/);
  await page.getByLabel('Code', { exact: true }).fill('000000');
  await next(page);
  await page.getByRole('alert').filter({ hasText: 'not right' }).waitFor();
  await page.getByLabel('Code', { exact: true }).fill('123456');
  await next(page);

  // What a password manager reads: one form, a name and a new password in it,
  // the focus in that field and an address of its own (setup/page.tsx).
  await step(page, /Save the manage key/);
  const form = page.locator('form');
  assert.equal(await form.locator('[autocomplete=username]').inputValue(), 'manage-key');
  const field = form.locator('[autocomplete=new-password]');
  assert.equal(await field.inputValue(), key);
  assert.equal(await field.getAttribute('type'), 'password');
  assert.ok(await field.evaluate((input) => input === document.activeElement), 'the key has no focus');
  assert.equal(new URL(page.url()).hash, '#key');
  await page.getByRole('button', { name: 'Show', exact: true }).click();
  assert.equal(await field.getAttribute('type'), 'text');
  await page.getByRole('button', { name: 'Save and continue' }).click();

  await step(page, /Connect your boxes/);
  await page.getByText('hall').waitFor();
  await page.getByRole('button', { name: "Open the gateway's page" }).click();
  await page.getByRole('heading', { name: 'Boxes', level: 1 }).waitFor();
  assert.equal(new URL(page.url()).hash, '');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a gateway somebody else has just set up says so', async () => {
  const { page, context, errors } = await open(`/manage/#code=${Gateway.Code}`, { taken: true });
  await nameAdmin(page);
  await page.getByRole('alert').filter({ hasText: 'Someone has just set this edge gateway up' }).waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the manage key opens a gateway that is not set up', async () => {
  const { page, context, errors } = await open('/manage/', { width: 390 });
  await step(page, /Type the code/);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), 'the setup is wider than a phone');
  await page.getByRole('button', { name: /manage key/i }).click();
  await page.locator('[autocomplete=current-password]').fill(key);
  await page.keyboard.press('Enter');
  await page.getByRole('heading', { name: 'Boxes', level: 1 }).waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await closeServer();
finish();
