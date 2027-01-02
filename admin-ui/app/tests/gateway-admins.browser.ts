/* The named admins of an edge gateway (src/manage/{sign-in,admins}.tsx).
 *
 * What is checked: a gateway with admins asks for the name and the password,
 * then for the code, with the app to set up at a first sign-in; the token it
 * gives back opens the page, and Sign out ends it on the gateway; the manage
 * key still opens the page; and an admin is added, gets a new password and is
 * removed on the Administrators page. */

import type { Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const token = 'c'.repeat(64);
const key = 'a'.repeat(64);
const app = { secret: 'JBSWY3DPEHPK3PXP', uri: 'otpauth://totp/office:eva?secret=JBSWY3DPEHPK3PXP&issuer=LosOS' };

interface Admin {
  name: string;
  secondFactor: boolean;
  addedAt: number;
  addedBy: string;
}

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open(path: string, { first = false, signedIn = false } = {}) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  const sent: { what: string; body: unknown; auth: string | null }[] = [];
  let admins: Admin[] = [{ name: 'eva', secondFactor: !first, addedAt: 1, addedBy: 'manage-key' }];
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.route('**/manage/api/**', (route) => {
    const request = route.request();
    const what = `${request.method()} ${new URL(request.url()).pathname.replace('/manage/api/', '')}`;
    const body = JSON.parse(request.postData() ?? 'null');
    const auth = request.headers()['authorization'] ?? null;
    if (request.method() !== 'GET') sent.push({ what, body, auth });
    if (what === 'GET sign-in') return json(route, 200, { named: true });
    if (what === 'POST sign-in') {
      if (body.password !== 'right') return route.fulfill({ status: 403, body: 'wrong' });
      return json(route, 200, { ticket: 't', app: first ? app : null });
    }
    if (what === 'POST sign-in/code') {
      if (body.code !== '123456') return route.fulfill({ status: 403, body: 'wrong' });
      return json(route, 200, { name: 'eva', token });
    }
    if (what === 'DELETE session') return route.fulfill({ status: 204 });
    if (auth !== `Bearer ${token}` && auth !== `Bearer ${key}`) return json(route, 401, {});
    if (what === 'POST admins') {
      if (body.password.length < 8) return json(route, 400, { error: 'the password is too short' });
      admins = [...admins, { name: body.name, secondFactor: false, addedAt: 2, addedBy: 'eva' }];
    }
    if (what.startsWith('DELETE admins/')) admins = admins.filter((one) => what !== `DELETE admins/${one.name}`);
    if (what.includes(' admins')) return json(route, 200, { you: 'eva', admins, boxes: [] });
    if (what === 'GET boxes') return json(route, 200, { boxes: [] });
    if (what === 'GET fleet') return json(route, 200, { options: [], boxes: [] });
    return json(route, 404, { error: 'no such route' });
  });
  if (signedIn) await page.addInitScript((kept) => window.sessionStorage.setItem('losos-token', kept), token);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, context, errors, sent };
}

console.log('admin-ui gateway admin checks');

await check('an admin signs in with a name, a password and a code, and out again', async () => {
  const { page, context, errors, sent } = await open('/manage/');
  await page.getByLabel('Name').fill('eva');
  await page.getByLabel('Password').fill('guess');
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByRole('alert').filter({ hasText: 'is wrong' }).waitFor();
  await page.getByLabel('Password').fill('right');
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByLabel(/code/i).fill('123456');
  assert.equal(await page.getByTestId('admin-app-secret').count(), 0, 'an app is set up again');
  await page.getByRole('button', { name: 'Sign in' }).click();
  await page.getByRole('heading', { name: 'Boxes', level: 1 }).waitFor();
  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.getByLabel('Name').waitFor();
  assert.deepEqual(sent.at(-1), { what: 'DELETE session', body: null, auth: `Bearer ${token}` });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a first sign-in shows the app to set up', async () => {
  const { page, context } = await open('/manage/', { first: true });
  await page.getByLabel('Name').fill('eva');
  await page.getByLabel('Password').fill('right');
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByRole('img', { name: 'QR code for the authenticator app' }).waitFor();
  assert.equal(await page.getByTestId('admin-app-secret').innerText(), app.secret);
  await context.close();
});

await check('the manage key still opens the page', async () => {
  const { page, context } = await open('/manage/');
  await page.getByRole('button', { name: 'Use the manage key' }).click();
  await page.getByLabel('Manage key').fill(key);
  await page.getByRole('button', { name: 'Sign in' }).click();
  await page.getByRole('heading', { name: 'Boxes', level: 1 }).waitFor();
  await context.close();
});

await check('admins are added, get a new password and are removed', async () => {
  const { page, context, errors, sent } = await open('/manage/admins', { signedIn: true });
  await page.getByText('eva (you)', { exact: true }).waitFor();
  await page.getByRole('button', { name: 'Add administrator' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByLabel('Name').fill('adam');
  await dialog.getByLabel('Password').fill('short');
  await dialog.getByRole('button', { name: 'Add administrator' }).click();
  await dialog.getByRole('alert').filter({ hasText: 'too short' }).waitFor();
  await dialog.getByLabel('Password').fill('long enough now');
  await dialog.getByRole('button', { name: 'Add administrator' }).click();
  const adam = page.locator('[data-admin="adam"]');
  await adam.waitFor();
  assert.match(await adam.innerText(), /next sign-in/);

  await adam.getByRole('button', { name: 'New password' }).click();
  await dialog.getByLabel('Password').fill('another long one');
  await dialog.getByLabel('Set up the authenticator app again').check();
  await dialog.getByRole('button', { name: 'Save' }).click();
  await dialog.waitFor({ state: 'hidden' });
  const renewed = { password: 'another long one', forgetApp: true };
  assert.deepEqual(sent.at(-1), { what: 'POST admins/adam/password', body: renewed, auth: `Bearer ${token}` });

  await adam.getByRole('button', { name: 'Remove' }).click();
  await dialog.getByRole('button', { name: 'Remove' }).click();
  await adam.waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await closeServer();
finish();
