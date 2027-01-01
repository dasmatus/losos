/* The people an edge gateway keeps for its boxes (src/manage/people/).
 *
 * What is checked: the page lists the gateway's people and the accounts only
 * one box has; someone is added, suspended and removed; an account of one box
 * goes on every box after asking; the sign-in rules can be saved while nobody
 * has set them; a new password is judged by the gateway's own rules; and a
 * box that did not take the people is named with its reason. */

import type { Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const key = 'a'.repeat(64);
const eva = { name: 'eva', displayName: 'Eva K', groups: ['losos-apps'], suspended: false, twoFactor: true, owns: [] };
const start = {
  people: [eva],
  elsewhere: [{ box: 'desk', name: 'mina', displayName: 'Mina', owner: false }],
  roles: [{ id: 'press', name: 'Press', sections: ['storage'] }],
  rules: { twoFactor: null as boolean | null, passwordDays: null as number | null, passwords: null as string | null },
  sections: ['apps', 'storage', 'account'],
  boxes: [
    { id: 'office-box', state: 'inStep', message: null as string | null },
    { id: 'desk', state: 'failed', message: 'the disk is full' },
  ],
};

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open(passwords: string | null = null) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  const sent: { what: string; body: unknown }[] = [];
  const now = structuredClone(start);
  now.rules.passwords = passwords;
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.route('**/api/password-rules', (route) => {
    errors.push('the gateway has no such route');
    return json(route, 404, {});
  });
  await page.route('**/manage/api/**', (route) => {
    const request = route.request();
    const what = `${request.method()} ${new URL(request.url()).pathname.replace('/manage/api/', '')}`;
    const body = JSON.parse(request.postData() ?? 'null');
    if (request.method() !== 'GET') sent.push({ what, body });
    if (what === 'POST people') now.people.push({ ...eva, ...body, twoFactor: false });
    if (what === 'POST people/eva') Object.assign(now.people[0]!, body);
    if (what === 'DELETE people/eva') now.people = now.people.filter((one) => one.name !== 'eva');
    if (what === 'POST people/mina/adopt') now.elsewhere = [];
    if (what === 'POST rules') Object.assign(now.rules, body);
    return json(route, 200, now);
  });
  await page.addInitScript((kept) => window.sessionStorage.setItem('losos-token', kept), key);
  await page.goto(`${origin}/manage/people`, { waitUntil: 'networkidle' });
  const person = (name: string) => page.locator(`[data-person="${name}"]`);
  return { page, context, errors, sent, person, dialog: page.getByRole('dialog') };
}

console.log('admin-ui gateway people checks');

await check('a person is suspended and removed on every box', async () => {
  const { page, context, errors, sent, person, dialog } = await open();
  await person('eva').getByRole('button', { name: 'Suspend' }).click();
  await dialog.getByRole('button', { name: 'Suspend' }).click();
  await person('eva').getByRole('button', { name: 'End suspension' }).click();
  await person('eva').getByRole('button', { name: 'Suspend' }).waitFor();
  assert.deepEqual(sent.map((one) => one.body), [{ suspended: true }, { suspended: false }]);
  await person('eva').getByRole('button', { name: 'Remove' }).click();
  await dialog.getByRole('button', { name: 'Remove' }).click();
  await page.getByText('Nobody yet').waitFor();
  assert.equal(sent.at(-1)?.what, 'DELETE people/eva');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('someone is added, held to the rules of the gateway', async () => {
  const { page, context, errors, sent, person } = await open('rule "At least 16 characters" { password.len() >= 16 }');
  const add = page.getByTestId('users-add');
  await page.getByTestId('users-name').fill('adam');
  await page.getByTestId('users-password').fill('Correct-horse-4');
  await page.getByTestId('users-form').getByText('At least 16 characters').waitFor();
  assert.equal(await add.isDisabled(), true, 'a password that breaks a rule can be sent');
  await page.getByTestId('users-password').fill('Correct-horse-42');
  await add.click();
  await person('adam').waitFor();
  const body = { name: 'adam', displayName: '', password: 'Correct-horse-42', groups: ['losos-account'] };
  assert.deepEqual(sent.at(-1), { what: 'POST people', body });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('an account of one box goes on every box after asking', async () => {
  const { page, context, sent, dialog } = await open();
  await page.locator('[data-account="mina"]').getByRole('button', { name: 'Put on every box' }).click();
  await dialog.getByText('takes this password').waitFor();
  await dialog.getByRole('button', { name: 'Put on every box' }).click();
  await page.locator('[data-account="mina"]').waitFor({ state: 'detached' });
  assert.deepEqual(sent, [{ what: 'POST people/mina/adopt', body: { box: 'desk' } }]);
  await context.close();
});

await check('rules nobody set yet can be saved as they stand', async () => {
  const { page, context, sent } = await open();
  await page.getByText('each box keeps its own rules').waitFor();
  await page.getByTestId('users-rules-save').click();
  await page.getByText('each box keeps its own rules').waitFor({ state: 'detached' });
  assert.deepEqual(sent, [{ what: 'POST rules', body: { twoFactor: false, passwordDays: 0 } }]);
  assert.equal(await page.getByTestId('users-rules-save').isDisabled(), true, 'nothing is left to save');
  await context.close();
});

await check('a box that did not take the people is named', async () => {
  const { page, context } = await open();
  assert.equal(await page.getByTestId('people-behind').innerText(), 'desk did not take the people: the disk is full');
  await context.close();
});

await browser.close();
await closeServer();
finish();
