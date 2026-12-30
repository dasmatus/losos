/* The edge's manage page on a slow edge: signing in, a box, the shared
 * settings, the statistics and back never stop at a spinner or an empty page, and what is shown of a
 * box is always that box's own. Every answer is a third of a second late. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { waitsSoFar, watchWaits } from './waiting-watch.ts';

enum Late {
  Ms = 300,
}

enum Manage {
  Key = 'cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc',
}

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

const box = (id: string) => ({ id, hostname: id, seenAgoSecs: 12, managed: true });
const app = (release: string) => ({
  release, kind: 'compose', title: null, runAs: 'notshared', frontPort: 30080, appPort: 80, phase: 'running', message: null, updatedAt: 0,
});
const statistics = { available: false, reason: 'Nothing was counted yet' };
const option = {
  name: 'cloud.trashDays', group: 'cloud', editor: { kind: 'int', min: 0, max: null }, nixType: 'int', description: 'Days', default: 30,
  defaultText: null, current: 30, danger: false, fixed: null, readOnly: false, hidden: false, set: '30', needs: null, perBox: false,
  decided: true, mixed: false,
};
const kept = (id: string) => ({ id, state: 'inStep', message: null, own: false });
const gateway = { name: 'losos-edge', passport: null, uplink: null, enrolled: [], cluster: null, main: [], edge: null };

function answer(path: string): unknown {
  if (path === '/manage/api/boxes') return { boxes: [box('office-box'), box('reception')] };
  if (path === '/manage/api/statistics') return statistics;
  if (path === '/manage/api/gateway') return gateway;
  if (path === '/manage/api/fleet') return { options: [option], boxes: [kept('office-box'), kept('reception')] };
  if (path.startsWith('/manage/api/fleet/boxes/')) return { options: [option] };
  const into = /^\/manage\/api\/boxes\/([^/]+)\/api\/apps$/.exec(path);
  return into === null ? null : { available: true, apps: [app(`app-of-${into[1]}`)] };
}

async function open(signedIn: boolean, path = '/manage/') {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 }, locale: 'en-US' });
  context.setDefaultTimeout(10_000);
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.route('**/manage/api/**', async (route: Route) => {
    const said = answer(new URL(route.request().url()).pathname);
    const known = route.request().headers()['authorization'] === `Bearer ${Manage.Key}`;
    await Bun.sleep(Late.Ms);
    const status = !known ? 401 : said === null ? 404 : 200;
    await route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(said ?? { error: 'no such route' }) }).catch(() => undefined);
  });
  if (signedIn) await page.addInitScript((key) => sessionStorage.setItem('losos-token', key), Manage.Key as string);
  await watchWaits(page);
  await page.goto(origin + path);
  return { page, context, errors };
}

const main = (page: Page) => page.locator('main');
const boxes = (page: Page) => page.getByTestId('box-office-box').waitFor();

await check('signing in keeps the form until the boxes are there', async () => {
  const { page, context, errors } = await open(false);
  await page.getByLabel('Manage key').fill(Manage.Key);
  await waitsSoFar(page);
  await page.getByRole('button', { name: 'Sign in' }).click();
  await boxes(page);
  // The one spinner is in the button that was pressed.
  assert.deepEqual((await waitsSoFar(page)).filter(({ what }) => what !== 'spinner'), []);
  await main(page).getByText('losos-edge').waitFor();
  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.getByLabel('Manage key').waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a box, the statistics and the list again never show a wait', async () => {
  const { page, context, errors } = await open(true);
  await boxes(page);
  await waitsSoFar(page);
  const steps: [string, () => Promise<void>, string][] = [
    ['a box', () => page.getByTestId('box-office-box').getByRole('link').click(), 'app-of-office-box'],
    ['the list', () => page.getByRole('link', { name: 'Boxes', exact: true }).click(), 'reception'],
    ['another box', () => page.getByTestId('box-reception').getByRole('link').click(), 'app-of-reception'],
    ['the settings', () => page.getByRole('link', { name: 'Settings', exact: true }).click(), 'Settings for all 2 boxes'],
    ['the statistics', () => page.getByRole('link', { name: 'Statistics', exact: true }).click(), 'Nothing was counted yet'],
    ['the list again', () => page.getByRole('link', { name: 'Boxes', exact: true }).click(), 'reception'],
  ];
  for (const [name, go, shows] of [...steps, ...steps]) {
    await go();
    await main(page).getByText(shows, { exact: false }).first().waitFor();
    assert.deepEqual(await waitsSoFar(page), [], `${name} made the person wait`);
  }
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a box shows its own apps when another was open before it', async () => {
  const { page, context } = await open(true);
  await boxes(page);
  await page.getByTestId('box-office-box').getByRole('link').click();
  await main(page).getByText('app-of-office-box').waitFor();
  await page.getByRole('link', { name: 'Boxes', exact: true }).click();
  await page.getByTestId('box-reception').getByRole('link').click();
  await main(page).getByText('app-of-reception').waitFor();
  assert.equal(await main(page).getByText('app-of-office-box').count(), 0);
  // Straight from one box to the other, as the browser's history does.
  await page.evaluate(() => history.go(-2));
  await main(page).getByText('app-of-office-box').waitFor();
  assert.equal(await main(page).getByText('app-of-reception').count(), 0);
  await context.close();
});

await check('a box that cannot be reached still shows its settings', async () => {
  const { page, context } = await open(true);
  await boxes(page);
  await page.route('**/api/boxes/reception/api/apps', () => undefined);
  await page.getByTestId('box-reception').getByRole('link').click();
  await main(page).getByRole('searchbox').waitFor({ timeout: 4000 });
  await context.close();
});

await browser.close();
await close();
finish();
