/* The settings an edge gateway keeps for all its boxes (src/manage/fleet/):
 * every option has a row or a link to the boxes, an Apply sends only what
 * changed, an option can be given back, a dangerous one asks first, a box's
 * page sets values for it alone, and the list says how far each box is. */

import type { Locator, Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const key = 'a'.repeat(64);

interface Row {
  name: string;
  managed?: boolean;
  perBox?: boolean;
  hidden?: boolean;
  readOnly: boolean;
  danger: boolean;
  set?: string | null;
  decided?: boolean;
  mixed?: boolean;
}

const document = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();
const managed: Row[] = document.options.filter((option: Row) => option.managed === true);
const rows = (): Row[] =>
  managed.map((option) => ({ ...option, set: null, decided: false, mixed: option.name === 'cloud.trashDays' }));
const drawn = managed.filter((option) => option.hidden !== true && !option.readOnly);

const boxes = [
  { id: 'office-box', state: 'inStep', message: null, own: true },
  { id: 'reception', state: 'failed', message: 'the build ended with an error', own: false },
  { id: 'workshop', state: 'offline', message: null, own: false },
  { id: 'attic', state: 'waiting', message: null, own: false },
];

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Input {
  set: Record<string, string | null>;
  clear: string[];
}

async function open(path: string, refuse = false) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  const posts: { path: string; body: Input }[] = [];
  const kept: Record<string, Row[]> = {};
  await page.route('**/manage/api/**', (route) => {
    const request = route.request();
    const { pathname } = new URL(request.url());
    if (pathname === '/manage/api/boxes') {
      return json(route, 200, { boxes: boxes.slice(0, 2).map(({ id }) => ({ id, hostname: id, seenAgoSecs: 5, managed: true })) });
    }
    if (!pathname.startsWith('/manage/api/fleet')) return json(route, 404, { error: 'no such route' });
    const options = (kept[pathname] ??= rows());
    if (request.method() === 'POST') {
      const body: Input = JSON.parse(request.postData() ?? '{}');
      posts.push({ path: pathname, body });
      if (refuse) return json(route, 400, { error: 'cloud.trashDays: not a whole number' });
      for (const row of options) {
        if (body.clear.includes(row.name)) row.decided = false;
        if (row.name in body.set) Object.assign(row, { set: body.set[row.name], decided: true, mixed: false });
      }
    }
    return json(route, 200, pathname === '/manage/api/fleet' ? { options, boxes } : { options });
  });
  await page.addInitScript((token) => window.sessionStorage.setItem('losos-token', token), key);
  await page.goto(`${origin}/manage${path}`, { waitUntil: 'networkidle' });
  return { page, context, errors, posts };
}

const row = (page: Page, name: string) => page.locator(`[data-option="${name}"]`);

/* The folds start closed; a search opens what it finds. */
async function find(page: Page, name: string) {
  await page.getByRole('searchbox').fill(name);
  await row(page, name).waitFor();
  return row(page, name);
}

/* A text field hands its value over when it is left. */
async function type(found: Locator, text: string) {
  await found.locator('input').fill(text);
  await found.locator('input').blur();
}

/** Open every fold that is closed. */
async function unfold(page: Page) {
  const closed = page.locator('main button[aria-expanded="false"]');
  for (let left = await closed.count(); left > 0; left = await closed.count()) await closed.first().click();
}

console.log('admin-ui edge gateway settings checks');

await check('every option the gateway may set has a row', async () => {
  const { page, context, errors } = await open('/settings');
  await page.getByRole('heading', { name: 'Settings for all 4 boxes', level: 1 }).waitFor();
  await unfold(page);
  const names = await page.locator('[data-option]').evaluateAll((all) => all.map((one) => one.getAttribute('data-option')));
  assert.deepEqual([...names].sort(), drawn.map((option) => option.name).sort());
  for (const option of drawn) {
    const control = row(page, option.name).locator('input, select, textarea, a[href]').first();
    assert.equal(await control.count(), 1, `${option.name} has nothing to change it with`);
  }
  assert.deepEqual(errors, []);
  await context.close();
});

await check('an Apply sends only what changed, and an option can be given back', async () => {
  const { page, context, posts, errors } = await open('/settings');
  const trash = await find(page, 'cloud.trashDays');
  assert.match(await trash.innerText(), /Differs between boxes/);
  await type(trash, '14');
  await page.getByRole('button', { name: 'Apply' }).click();
  await page.getByText('Saved. The boxes are taking it on', { exact: true }).first().waitFor();
  assert.deepEqual(posts, [{ path: '/manage/api/fleet', body: { set: { 'cloud.trashDays': '14' }, clear: [] } }]);
  assert.equal(await trash.getAttribute('data-decided'), 'yes');

  await trash.getByRole('button', { name: 'Stop setting' }).click();
  assert.equal(await trash.getAttribute('data-decided'), 'no');
  await page.getByRole('button', { name: 'Apply' }).click();
  await page.getByRole('button', { name: 'Apply' }).waitFor({ state: 'hidden' });
  assert.deepEqual(posts[1]?.body, { set: {}, clear: ['cloud.trashDays'] });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a value of the wrong kind cannot be applied, and a refusal keeps the draft', async () => {
  const { page, context, posts } = await open('/settings', true);
  const trash = await find(page, 'cloud.trashDays');
  await type(trash, 'soon');
  assert.equal(await page.getByRole('button', { name: 'Apply' }).isDisabled(), true);
  await type(trash, '21');
  await page.getByRole('button', { name: 'Apply' }).click();
  await page.getByText('Could not save the settings', { exact: true }).first().waitFor();
  assert.equal(await trash.locator('input').inputValue(), '21');
  assert.equal(posts.length, 1);
  await context.close();
});

await check('an option that can lock people out asks first', async () => {
  const danger = drawn.find((option) => option.danger && option.perBox !== true);
  assert.ok(danger, 'no option marked danger is the gateway\'s to set');
  const { page, context, posts } = await open('/settings');
  const found = await find(page, danger.name);
  const control = found.locator('[data-slot="switch"], input, select').first();
  if ((await control.getAttribute('data-slot')) === 'switch') await control.click();
  else {
    await control.fill('8099');
    await control.blur();
  }
  await page.getByRole('button', { name: 'Apply' }).click();
  await page.getByRole('dialog').waitFor();
  assert.equal(posts.length, 0);
  await page.getByRole('button', { name: 'Change it' }).click();
  await page.getByText('Saved. The boxes are taking it on', { exact: true }).first().waitFor();
  assert.deepEqual(Object.keys(posts[0]!.body.set), [danger.name]);
  await context.close();
});

await check('a box has values of its own on its page', async () => {
  const { page, context, posts } = await open('/settings');
  const shared = await find(page, 'hostName');
  await shared.getByRole('link', { name: 'Set per box' }).click();
  await page.getByTestId('box-office-box').getByRole('link', { name: 'This box only' }).click();
  const name = await find(page, 'hostName');
  await type(name, 'front-desk');
  await page.getByRole('button', { name: 'Apply' }).click();
  await page.getByRole('button', { name: 'Change it' }).click();
  await page.getByText('Saved. The boxes are taking it on', { exact: true }).first().waitFor();
  await name.getByRole('button', { name: 'Use the shared value' }).waitFor();
  assert.deepEqual(posts, [
    { path: '/manage/api/fleet/boxes/office-box', body: { set: { hostName: '"front-desk"' }, clear: [] } },
  ]);
  await context.close();
});

await check('the list says how far each box is, one out of reach included', async () => {
  const { page, context } = await open('/');
  const words = async (id: string) => (await page.getByTestId(`box-${id}`).innerText()).replace(/\s+/g, ' ');
  await page.getByTestId('box-attic').waitFor();
  assert.match(await words('office-box'), /Up to date/);
  assert.match(await words('reception'), /Could not take the settings/);
  assert.match(await words('reception'), /the build ended with an error/);
  assert.match(await words('workshop'), /Offline, takes the settings when it is back/);
  assert.match(await words('attic'), /Taking the settings/);
  await context.close();
});

await browser.close();
await closeServer();
finish();
