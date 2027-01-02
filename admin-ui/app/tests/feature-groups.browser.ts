/* Settings > Features as an accordion (src/screens/settings/feature-groups.ts):
 * the groups, which one starts open, the count beside each title, and a link
 * to one feature opening its group. Against dist/, the API stubbed, with the
 * real option document (LOSOS_OPTIONS_JSON) or the fixture. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';

enum Name {
  Trigger = '[data-slot=accordion-trigger]',
  Gifs = 'chat.gifs.tenor.enable',
}

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const doc = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();

/** The pane with the folds as shipped, not the checks' "Open all". */
async function open(path = '/settings/features'): Promise<Page> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await page.addInitScript(() => {
    localStorage.setItem('losos-check-folds-shipped', '1');
    localStorage.removeItem('losos-settings-folds');
  });
  await shellRoutes(page);
  const json = (route: Route, body: unknown) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
  await page.route('**/api/settings', (route) => json(route, { hostName: 'mattbox', sharingMyStorage: false, proxyEnable: false, clusterEnable: false }));
  await page.route('**/api/options', (route) =>
    json(route, { ...doc, available: true, stray: [], options: doc.options.map((option: object) => ({ ...option, set: null })) }),
  );
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  await page.getByTestId('features-pane').waitFor();
  return page;
}

const group = (page: Page, id: string) => page.locator(`[data-group="${id}"]`);
const expanded = (page: Page, id: string) => group(page, id).locator(Name.Trigger).getAttribute('aria-expanded');

await check('the features are in groups, the first open and the rest folded', async () => {
  const page = await open();
  const ids = await page.locator('[data-group]').evaluateAll((nodes) => nodes.map((node) => (node as HTMLElement).dataset.group));
  assert.deepEqual(ids, ['files', 'talk', 'code', 'apps', 'others', 'box'], 'a feature without a group is under "More": place it in feature-groups.ts');
  assert.equal(await expanded(page, 'files'), 'true');
  for (const id of ids.slice(1)) assert.equal(await expanded(page, id!), 'false', `${id} starts open`);
  await page.close();
});

await check('each title counts what is on, and follows a switch', async () => {
  const page = await open();
  const talk = group(page, 'talk');
  const count = async () => {
    const switches = talk.locator('input[role=switch]');
    const on = await switches.evaluateAll((nodes) => nodes.filter((node) => (node as HTMLInputElement).checked).length);
    return { on, text: `${on} of ${await switches.count()} on` };
  };
  const before = await count();
  await talk.locator(Name.Trigger).getByText(before.text).waitFor();
  await talk.locator(Name.Trigger).click();
  await page.locator(`[data-option="${Name.Gifs}"] [data-slot=switch]`).click();
  await talk.locator(Name.Trigger).getByText(`${before.on + 1} of`).waitFor();
  assert.equal((await count()).on, before.on + 1);
  // Folding the group keeps the change.
  await talk.locator(Name.Trigger).click();
  await page.getByText('1 change not applied yet').waitFor();
  await page.close();
});

await check("the Advanced pane's link to a feature opens its group", async () => {
  const page = await open(`/settings/features#feature-chat-gifs-tenor`);
  await page.locator(`[data-option="${Name.Gifs}"]`).waitFor();
  assert.equal(await expanded(page, 'talk'), 'true');
  await page.close();
});

await browser.close();
closeServer();
finish();
