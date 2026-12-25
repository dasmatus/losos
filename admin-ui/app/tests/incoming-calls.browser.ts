/* A call that rings away from LosOS Chat, and what a notification keeps.
 *
 * The box's call service is played by the check (GET /calls/api/rings, as
 * backend/src/calls/rings_wire.rs has it); the answered call's own document
 * is a stand-in, since tests/calls.browser.ts and the VM test run a real
 * one. Real dist/ under the box's CSP, the admin pages and LosOS Cloud. */

import type { Locator, Page, Route } from 'playwright';
import assert from './assert.ts';
import { type FakeSocket, launch, routeWebSocket, runner, serve, shellRoutes } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch({ args: ['--autoplay-policy=no-user-gesture-required'] });
const { check, finish } = runner();

const eva = { call: 'c1', room: '!dm:box', caller: '@eva:box', callerName: 'Eva', video: true, left: 90_000 };
const answering = `<!doctype html><title>call</title><button onclick="parent.postMessage({answer:'over'},'*');parent.postMessage({answer:'done'},'*')">Hang up</button>`;

interface Opened {
  page: Page;
  box: FakeSocket;
  declined: string[];
  refused: string[];
}

async function open(path: string, bell: object = { entries: [], dnd: false }): Promise<Opened> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
  const page = await context.newPage();
  const declined: string[] = [];
  const refused: string[] = [];
  page.on('console', (m) => m.text().includes('Content Security Policy') && refused.push(m.text()));
  page.on('pageerror', (e) => refused.push(String(e)));
  await shellRoutes(page);
  await page.route('**/api/settings', (route) => route.fulfill({ json: { hostName: 'mattbox', proxyEnable: false } }));
  await page.route('**/api/profiles', (route) => route.fulfill({ json: { people: [{ name: 'eva', displayName: 'Eva', accent: 'violet', picture: null, banner: null }] } }));
  await page.route('**/cloud/api/**', (route: Route) => route.fulfill({ json: { devices: [] } }));
  await page.route('**/calls/api/calls', (route) => route.fulfill({ json: { ready: true } }));
  await page.route('**/calls/api/decline', (route) => {
    const { call } = route.request().postDataJSON() as { call: string };
    declined.push(call);
    return route.fulfill({ json: { call } });
  });
  await page.route('**/chat/answer.html', (route) => route.fulfill({ contentType: 'text/html', body: answering }));
  await page.addInitScript((s) => {
    if (window.parent === window && localStorage.getItem('losos.notificationCentre.v2.person:matus') === null) localStorage.setItem('losos.notificationCentre.v2.person:matus', s);
  }, JSON.stringify(bell));
  const dialled = Promise.withResolvers<FakeSocket>();
  await routeWebSocket(page, /\/calls\/api\/rings/, (socket) => {
    socket.send(JSON.stringify({ type: 'rings', rings: [] }));
    dialled.resolve(socket);
  });
  await page.goto(origin + path);
  return { page, box: await dialled.promise, declined, refused };
}

const say = (box: FakeSocket, what: object) => box.send(JSON.stringify(what));
const card = (page: Page) => page.locator('[data-ringing]');
const kept = (page: Page) =>
  page.evaluate(() => (JSON.parse(localStorage.getItem('losos.notificationCentre.v2.person:matus') ?? '{"entries":[]}') as { entries: { title: string; actions?: { kind: string; href: string }[] }[] }).entries);

/* Every action is an icon: drawn, named for a screen reader, and wordless. */
async function iconsOnly(actions: Locator): Promise<string[]> {
  const names: string[] = [];
  for (const one of await actions.all()) {
    assert.equal((await one.innerText()).trim(), '', 'a word on an action');
    assert.equal(await one.locator('svg').count(), 1, 'an action without an icon');
    names.push((await one.getAttribute('aria-label')) ?? '');
  }
  return names;
}

for (const [where, path] of [['a settings page', '/settings/network'], ['LosOS Cloud', '/cloud/devices']] as const) {
  await check(`a call rings on ${where}, and is answered without leaving it`, async () => {
    const { page, box, refused } = await open(path);
    say(box, { type: 'ring', ring: eva });
    await card(page).waitFor();
    assert.match(await card(page).innerText(), /Eva/);
    assert.deepEqual(await iconsOnly(card(page).getByRole('button')), ['Decline', 'Answer without video', 'Answer']);
    await card(page).getByRole('button', { name: 'Answer', exact: true }).click();
    const frame = page.locator('[data-answer-frame="c1"]');
    await frame.waitFor();
    assert.equal(await frame.getAttribute('src'), '/chat/answer.html#room=%21dm%3Abox&call=c1&video=1');
    assert.equal(await card(page).count(), 0, 'it still rings');
    say(box, { type: 'over', call: 'c1', missed: false });
    await page.frameLocator('[data-answer-frame]').getByRole('button', { name: 'Hang up' }).click();
    await frame.waitFor({ state: 'detached' });
    assert.equal(new URL(page.url()).pathname, path, 'the page went elsewhere');
    assert.deepEqual(await kept(page), [], 'an answered call was listed under the bell');
    assert.deepEqual(refused, []);
    await page.context().close();
  });
}

await check('declining tells the box and stops the ring', async () => {
  const { page, box, declined } = await open('/');
  say(box, { type: 'ring', ring: { ...eva, video: false } });
  await card(page).waitFor();
  assert.deepEqual(await iconsOnly(card(page).getByRole('button')), ['Decline', 'Answer']);
  await card(page).getByRole('button', { name: 'Decline' }).click();
  await card(page).waitFor({ state: 'detached' });
  assert.deepEqual(declined, ['c1']);
  await page.context().close();
});

await check('a missed call waits under the bell with icons to call back and to write', async () => {
  const { page, box } = await open('/');
  say(box, { type: 'ring', ring: eva });
  await card(page).waitFor();
  say(box, { type: 'over', call: 'c1', missed: true });
  await card(page).waitFor({ state: 'detached' });
  await page.getByTestId('notification-bell').click();
  const row = page.locator('[data-notification-entry="call-c1"]');
  await row.waitFor();
  assert.match(await row.innerText(), /Missed call/);
  assert.deepEqual(await iconsOnly(row.locator('[data-notification-action]')), ['Video call', 'Reply']);
  await page.context().close();
});

await check('do not disturb keeps a call quiet and still lists it when missed', async () => {
  const { page, box } = await open('/', { entries: [], dnd: true });
  say(box, { type: 'ring', ring: eva });
  await page.waitForTimeout(500);
  assert.equal(await card(page).count(), 0, 'it rang through do not disturb');
  say(box, { type: 'over', call: 'c1', missed: true });
  await page.waitForFunction(() => localStorage.getItem('losos.notificationCentre.v2.person:matus')?.includes('Missed call'));
  await page.context().close();
});

await browser.close();
await close();
finish();
