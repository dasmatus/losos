/* The edge gateway's offer to take its boxes into the mesh
 * (src/manage/fleet/mesh-offer.tsx): on the boxes and on their settings, one
 * press for all, and put off until another box connects. */

import type { Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const shots: string | undefined = Bun.env.LOSOS_SHOTS;

const key = 'a'.repeat(64);
const document = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();
const managed = document.options.filter((option: { managed?: boolean }) => option.managed === true);

interface Mesh {
  set?: string | null;
  decided?: boolean;
  mixed?: boolean;
}

async function open(path: string, ids: string[], mesh: Mesh = {}) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const posts: unknown[] = [];
  const names = [...ids];
  const options = managed.map((option: { name: string }) => ({
    ...option, set: null, decided: false, mixed: false, ...(option.name === 'cluster.enable' ? mesh : {}),
  }));
  const json = (route: Route, body: unknown) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
  await page.route('**/manage/api/**', (route) => {
    const { pathname } = new URL(route.request().url());
    if (pathname === '/manage/api/boxes') return json(route, { boxes: names.map((id) => ({ id, hostname: id, seenAgoSecs: 5, managed: true })) });
    if (pathname !== '/manage/api/fleet') return route.fulfill({ status: 404, contentType: 'application/json', body: '{"error":"no such route"}' });
    if (route.request().method() === 'POST') {
      const body = JSON.parse(route.request().postData() ?? '{}');
      posts.push(body);
      for (const row of options) if (row.name in body.set) Object.assign(row, { set: body.set[row.name], decided: true });
    }
    return json(route, { options, boxes: names.map((id) => ({ id, state: 'inStep', message: null, own: false })) });
  });
  await page.addInitScript((token) => window.sessionStorage.setItem('losos-token', token), key);
  await page.goto(`${origin}/manage${path}`, { waitUntil: 'networkidle' });
  return { page, context, posts, names };
}

console.log('admin-ui the mesh offer of an edge gateway');

await check('one press takes every box in, from the boxes and from their settings', async () => {
  for (const path of ['/', '/settings']) {
    const { page, context, posts } = await open(path, ['office-box', 'reception', 'workshop']);
    const offer = page.getByTestId('mesh-offer');
    await offer.waitFor();
    assert.match(await offer.innerText(), /Your 3 boxes are not in a mesh yet/);
    if (shots !== undefined) await page.screenshot({ path: `${shots}/offer${path === '/' ? '-boxes' : '-settings'}.png` });
    await offer.getByRole('button', { name: 'Join the mesh with all 3' }).click();
    await offer.waitFor({ state: 'detached' });
    assert.deepEqual(posts, [{ set: { 'cluster.enable': 'true' }, clear: [] }]);
    await context.close();
  }
});

await check('put off, it stays away until another box connects, and names that one', async () => {
  const { page, context, posts, names } = await open('/', ['office-box', 'reception']);
  const offer = page.getByTestId('mesh-offer');
  await offer.getByRole('button', { name: 'Not now' }).click();
  await offer.waitFor({ state: 'detached' });
  await page.reload({ waitUntil: 'networkidle' });
  await page.getByTestId('box-office-box').waitFor();
  assert.equal(await offer.count(), 0);
  names.push('workshop');
  await page.reload({ waitUntil: 'networkidle' });
  assert.match(await offer.innerText(), /workshop just connected\. Your 3 boxes/);
  assert.deepEqual(posts, []);
  await context.close();
});

await check('a box with the name all boxes start with is named first', async () => {
  const { page, context } = await open('/', ['losos']);
  const offer = page.getByTestId('mesh-offer');
  await offer.waitFor();
  assert.equal(await offer.getByRole('button', { name: 'Join the mesh' }).count(), 0);
  assert.match((await offer.getByRole('link', { name: 'Name losos' }).getAttribute('href')) ?? '', /\/boxes\/losos#hostName$/);
  await context.close();
});

await check('none with no box, with the mesh on, or after it was turned off here', async () => {
  const cases: [string[], Mesh][] = [[[], {}], [['a-box'], { set: 'true' }], [['a-box'], { set: 'false', decided: true }]];
  for (const [ids, mesh] of cases) {
    const { page, context } = await open('/settings', ids, mesh);
    await page.getByRole('heading', { level: 1 }).waitFor();
    assert.equal(await page.getByTestId('mesh-offer').count(), 0, JSON.stringify([ids, mesh]));
    await context.close();
  }
});

await browser.close();
await close();
finish();
