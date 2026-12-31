/* Settings › Mesh › Hive (src/screens/settings/hive-section.tsx and
 * hive-pairing.tsx), over backend/plugins/hive's three routes.
 *
 * What is checked: the paired boxes are listed with their addresses, and the
 * one the edge has this box's people on says so; this box says whether it
 * stands in for others; a code shows grouped in fours; pairing sends what
 * was typed and lists the new box; a refused pairing names the reason; and a
 * box where hivemind does not answer says that instead of an empty list.
 *
 * LOSOS_SHOTS=<dir> saves the list and the shown code there, for the PR.
 * Same arrangement as the other files: the real dist/ bundle under the real
 * policy, the routes stubbed with page.route(). */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Page, Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const shots: string | undefined = Bun.env.LOSOS_SHOTS;

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const key = (c: string) => c.repeat(64);
const peer = (name: string, c: string, moved = false) => ({ name, url: `ws://${name}:2334`, key: key(c), moved });

interface Hive {
  on: boolean;
  standby: boolean;
  key: string | null;
  peers: ReturnType<typeof peer>[];
  pool: { name: string; key: string }[];
}

/** What the routes below answer: the box's settings, its edge and a paired hive. */
class Fixture {
  static settings() {
    return { sharingMyStorage: true, hostName: 'office-box', proxyEnable: true, clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00' };
  }

  static edge() {
    return { reachable: false, official: false, edges: [], lanSearched: true, configuredUrl: null, checkedAt: 1 };
  }

  static paired(): Hive {
    return { on: true, standby: true, key: key('c'), peers: [peer('attic.local', 'a'), peer('garage.local', 'b', true)], pool: [{ name: 'shed-box.local', key: key('e') }] };
  }
}

async function open(hive: Hive, pair?: (body: unknown) => [number, unknown], look: { width?: number; locale?: string } = {}) {
  const { width = 1280, locale = 'en-US' } = look;
  const context = await browser.newContext({ viewport: { width, height: 1400 }, locale });
  const page = await context.newPage();
  let view = hive;
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: true }),
  );
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'mesh', sharing: true }));
  await page.route('**/api/settings', (route) => json(route, 200, Fixture.settings()));
  await page.route('**/api/edge', (route) => json(route, 200, Fixture.edge()));
  await page.route('**/api/hive', (route) => json(route, 200, view));
  await page.route('**/api/hive/code', (route) => json(route, 200, { code: 'abcdefghijkmnpqrstuv' }));
  await page.route('**/api/hive/pair', (route) => {
    const [status, body] = pair?.(route.request().postDataJSON()) ?? [404, { error: 'not found' }];
    if (status === 200) view = { ...view, peers: [...view.peers, peer('shed.local', 'd')] };
    return json(route, status, body);
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  await page.goto(origin + '/settings/mesh', { waitUntil: 'networkidle' });
  const section = page.getByTestId('mesh-hive');
  await section.waitFor();
  return { page, context, section };
}

async function shoot(page: Page, name: string): Promise<void> {
  if (!shots) return;
  await page.getByTestId('mesh-hive').screenshot({ path: `${shots}/${name}.png` });
}

await check('the paired boxes are listed, and the one serving this box\'s people says so', async () => {
  const { page, context, section } = await open(Fixture.paired());
  const rows = section.getByTestId('hive-peer');
  await rows.first().waitFor();
  assert.equal(await rows.count(), 2);
  assert.match(await rows.nth(0).innerText(), /attic\.local[\s\S]*ws:\/\/attic\.local:2334/);
  assert.match(await rows.nth(1).innerText(), /Serving this box's people/);
  assert.doesNotMatch(await rows.nth(0).innerText(), /Serving/);
  assert.equal(await section.getByTestId('hive-standby').innerText(), 'Can stand in');
  // A box the gateway listed is there too, and nobody pairs it.
  const pooled = section.getByTestId('hive-pooled');
  assert.equal(await pooled.count(), 1);
  assert.match(await pooled.innerText(), /shed-box\.local[\s\S]*Same gateway/);
  // A fold of the Mesh page like its other sections, its title the trigger.
  assert.equal(await section.getAttribute('data-fold'), 'Hive');
  await shoot(page, 'hive-paired');
  await context.close();
});

await check('boxes behind the same gateway show with no pairing', async () => {
  const { page, context, section } = await open({ ...Fixture.paired(), peers: [] });
  await section.getByTestId('hive-pooled').waitFor();
  assert.equal(await section.getByText('No paired boxes yet').count(), 0);
  await shoot(page, 'hive-pooled');
  await context.close();
});

await check('a code shows grouped in fours', async () => {
  const { page, context, section } = await open(Fixture.paired());
  await section.getByRole('button', { name: 'Show a code' }).click();
  assert.equal(await section.getByTestId('hive-code').innerText(), 'abcd efgh ijkm npqr stuv');
  await shoot(page, 'hive-code');
  await context.close();
});

await check("on a phone nothing covers a paired box's name or a label of the pairing form", async () => {
  for (const locale of ['en-US', 'sk-SK', 'de-DE']) {
    const { page, context, section } = await open(Fixture.paired(), undefined, { width: 390, locale });
    const form = section.getByTestId('hive-pair');
    const labels = form.locator('label');
    assert.equal(await labels.count(), 2);
    for (const label of await labels.all()) {
      const words = await label.boundingBox();
      const field = await form.locator(`[id="${await label.getAttribute('for')}"]`).boundingBox();
      assert.ok(words && field && words.x + words.width <= field.x, `${locale}: ${JSON.stringify([words, field])}`);
      assert.ok(field.x + field.width <= 390, locale);
    }
    const row = section.getByTestId('hive-peer').nth(1);
    const name = await row.getByText('garage.local', { exact: true }).evaluate((node) => {
      const range = document.createRange();
      range.selectNodeContents(node);
      return range.getBoundingClientRect().right;
    });
    for (const part of await row.locator('div:last-child > span').all()) {
      const box = await part.boundingBox();
      assert.ok(box && name <= box.x && box.x + box.width <= 390, `${locale}: ${name} ${JSON.stringify(box)}`);
    }
    await shoot(page, `hive-phone-${locale}`);
    await context.close();
  }
});

await check('pairing sends what was typed and lists the new box', async () => {
  const sent: unknown[] = [];
  const { context, section } = await open({ ...Fixture.paired(), standby: false }, (body) => {
    sent.push(body);
    return [200, { name: 'shed.local' }];
  });
  assert.equal(await section.getByTestId('hive-standby').innerText(), 'Does not stand in');
  const pair = section.getByRole('button', { name: 'Pair', exact: true });
  assert.equal(await pair.isDisabled(), true, 'nothing typed yet');
  await section.getByLabel('Other box').fill('shed.local');
  await section.getByLabel('Its code').fill('ABCD EFGH IJKM NPQR STUV');
  await pair.click();
  await section.getByTestId('hive-peer').nth(2).waitFor();
  assert.deepEqual(sent, [{ address: 'shed.local', code: 'ABCD EFGH IJKM NPQR STUV' }]);
  assert.equal(await section.getByLabel('Other box').inputValue(), '');
  await context.close();
});

await check('a refused pairing names the reason and keeps what was typed', async () => {
  const { page, context, section } = await open(Fixture.paired(), () => [409, { error: 'the code was wrong' }]);
  await section.getByLabel('Other box').fill('shed.local');
  await section.getByLabel('Its code').fill('abcdefghijkmnpqrstuv');
  await section.getByRole('button', { name: 'Pair', exact: true }).click();
  await page.getByText('the code was wrong', { exact: true }).waitFor();
  assert.equal(await section.getByTestId('hive-peer').count(), 2);
  assert.equal(await section.getByLabel('Other box').inputValue(), 'shed.local');
  await context.close();
});

await check('a box where hivemind does not answer says so and offers no pairing', async () => {
  const { context, section } = await open({ on: false, standby: false, key: null, peers: [], pool: [] });
  await section.getByText('hivemind is not running on this box.').waitFor();
  assert.equal(await section.getByRole('button', { name: 'Show a code' }).count(), 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
