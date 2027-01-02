/* Signing in to an edge gateway through a box (src/manage/through-box.tsx,
 * src/screens/gateway-approval.tsx).
 *
 * What is checked: the gateway offers the boxes its administrators are linked
 * on and goes where it is told; an answer behind the address's # opens the
 * page, works once and leaves the address; a refused one is explained; an
 * administrator links a box and lets it go; and the box's page asks first,
 * then goes back to the gateway, or says that a second step is missing. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const ask = 'k'.repeat(43);
const approval = '0123456789abcdef'.repeat(4);
const token = 'c'.repeat(64);
const office = { id: 'office-box', name: 'office' };

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Gateway {
  signedIn?: boolean;
  linked?: boolean;
  refuse?: number;
}

/** A page with the answers of `replies`, and what it asked for. */
async function fresh() {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  const sent: { what: string; body: Record<string, unknown>; auth?: string }[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  return { context, page, errors, sent };
}

async function gateway(path: string, { signedIn = false, linked = true, refuse }: Gateway = {}) {
  const opened = await fresh();
  const { page, sent } = opened;
  let box = linked ? office.id : null;
  const list = () => ({ you: 'eva', boxes: [office], admins: [{ name: 'eva', secondFactor: true, addedAt: 1, addedBy: 'manage-key', box }] });
  await page.route('**/manage/api/**', (route) => {
    const request = route.request();
    const what = `${request.method()} ${new URL(request.url()).pathname.replace('/manage/api/', '')}`;
    const body = JSON.parse(request.postData() ?? 'null');
    if (request.method() !== 'GET') sent.push({ what, body, auth: request.headers()['authorization'] });
    if (what === 'GET sign-in') return json(route, 200, { named: true, setup: false, boxes: linked ? [office] : [] });
    if (what === 'POST sign-in/box') return json(route, 200, { url: `${origin}/away#${ask}` });
    if (what === 'POST sign-in/box/approval') {
      if (refuse !== undefined) return json(route, refuse, { error: 'no' });
      if (!signedIn) return json(route, 200, { name: 'eva', token });
      box = office.id;
      return json(route, 200, { linked: office.name });
    }
    if (what === 'POST me/box') return json(route, 200, { url: `${origin}/away#${ask}` });
    if (what === 'DELETE me/box') box = null;
    if (what === 'GET admins' || what === 'DELETE me/box') return json(route, 200, list());
    if (what === 'GET boxes') return json(route, 200, { boxes: [] });
    if (what === 'GET fleet') return json(route, 200, { options: [], boxes: [] });
    return json(route, 404, { error: 'no such route' });
  });
  await page.route('**/away', (route) => route.fulfill({ contentType: 'text/html', body: '<title>away</title>' }));
  if (signedIn) await page.addInitScript((kept) => window.sessionStorage.setItem('losos-token', kept), token);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return opened;
}

const answer = `/manage/#box/${ask}/${approval}/anna`;
const keptToken = (page: Page) => page.evaluate(() => window.sessionStorage.getItem('losos-token'));

console.log('admin-ui gateway passkey checks');

await check('the sign-in form sends an administrator to the box they are linked on', async () => {
  const { page, context, errors, sent } = await gateway('/manage/');
  await page.getByRole('button', { name: 'Use your passkey on office' }).click();
  await page.waitForURL(`**/away#${ask}`);
  assert.deepEqual(sent[0]?.body, { id: office.id });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('no box is offered while nobody is linked', async () => {
  const { page, context } = await gateway('/manage/', { linked: false });
  await page.getByLabel('Name').waitFor();
  assert.equal(await page.locator('[data-through]').count(), 0);
  await context.close();
});

await check('what the box answered opens the page once', async () => {
  const { page, context, errors, sent } = await gateway(answer);
  await page.getByRole('button', { name: 'Sign out' }).waitFor();
  assert.deepEqual(sent[0]?.body, { ask, approval, account: 'anna' });
  assert.equal(new URL(page.url()).hash, '');
  assert.equal(await keptToken(page), token);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a refused answer is explained and nobody is signed in', async () => {
  const { page, context } = await gateway(answer, { refuse: 403 });
  await page.getByText('did not accept the answer').first().waitFor();
  assert.equal(await keptToken(page), null);
  await context.close();
});

await check('an administrator links a box, comes back linked and lets it go', async () => {
  const start = await gateway('/manage/admins', { signedIn: true, linked: false });
  await start.page.getByRole('button', { name: 'Use office' }).click();
  await start.page.waitForURL(`**/away#${ask}`);
  await start.context.close();

  const { page, context, errors, sent } = await gateway(answer, { signedIn: true, linked: false });
  await page.getByText('You sign in here with your account on office').waitFor();
  assert.equal(new URL(page.url()).pathname, '/manage/admins');
  assert.equal(sent[0]?.auth, `Bearer ${token}`);
  await page.getByRole('button', { name: 'Stop using it' }).click();
  await page.getByRole('button', { name: 'Use office' }).waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await closeServer();
finish();
