/* The setup's last step: how the desktop arrives, what plain http offers
 * instead of a sign-in there, and a lost answer from LosOS Login. The box
 * is served as https://mattbox.local and http://mattbox.local. */

import type { Locator, Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { trustedState } from './setup-state.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

enum Box {
  Https = 'https://mattbox.local',
  Http = 'http://mattbox.local',
  Key = '7c',
  Password = 'Quiet-river-stone-4',
}

const account = { groups: ['losos-admins'], admin: true, sections: ['storage'], standalone: true, shared: [] };
const keyed = { ...account, name: null, spareKey: true };
const person = { ...account, name: 'matus', displayName: 'Matus', spareKey: false };

/** What was on screen the moment the desktop took the page's place. */
interface Arrival {
  /** Every cell of the window was filled. */
  covered: boolean;
  desktop: string;
}
type Watched = Window & { arrivals: Arrival[] };

/** Notes each arrival from inside the page, before the browser paints it. */
function watchArrivals(): void {
  const seen: Arrival[] = [];
  (window as unknown as Watched).arrivals = seen;
  new MutationObserver(() => {
    const docked = document.querySelector('[data-docked="true"]') !== null;
    if (!docked || seen.length > 0) return;
    const canvas = document.querySelector<HTMLCanvasElement>('canvas.wizard-wipe');
    const cells = canvas?.getContext('2d')?.getImageData(0, 0, canvas.width, canvas.height).data ?? [];
    const filled = cells.length > 0 && cells.every((value, at) => at % 4 !== 3 || value === 255);
    const desktop = document.querySelector('[data-testid="desktop"]');
    seen.push({
      covered: canvas?.hidden === false && filled,
      desktop: desktop === null ? 'missing' : getComputedStyle(desktop).opacity,
    });
  }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-docked'] });
}

/** An unclaimed box; `sessions` answers each question about the cookie. */
async function newBox(at: Box, sessions: number[] = [200]): Promise<{ page: Page; signIns: () => number }> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  await page.addInitScript(watchArrivals);
  await page.route(`${at}/**`, async (route) => {
    const { pathname, search } = new URL(route.request().url());
    await route.fulfill({ response: await route.fetch({ url: origin + pathname + search }) });
  });
  const json = (route: Route, body: unknown, status = 200) => route.fulfill({ status, json: body });
  let signIns = 0;
  await page.route('**/api/**', (route) => json(route, {}));
  await page.route('**/setup/state.json', (route) => json(route, trustedState()));
  await page.route('**/api/setup/claim', (route) => {
    const claimed = { claimed: true, user: 'notshared', name: 'matus', token: Box.Key.repeat(32) };
    return json(route, route.request().method() === 'POST' ? claimed : { claimed: false, ready: true });
  });
  await page.route('**/auth/api/health', (route) => json(route, { status: 'OK' }));
  await page.route('**/auth/api/firstfactor', (route) => {
    signIns += 1;
    return json(route, { status: 'OK' });
  });
  await page.route('**/api/me', (route) => {
    if (route.request().headers()['authorization'] !== undefined) return json(route, keyed);
    if (signIns === 0) return json(route, { error: 'unauthorized' }, 401);
    const status = sessions.length > 1 ? sessions.shift() : sessions[0];
    return json(route, status === 200 ? person : {}, status);
  });
  await page.goto(`${at}/`);
  return { page, signIns: () => signIns };
}

async function toLastStep(page: Page): Promise<void> {
  const name = page.locator('input[name="username"]');
  const stay = page.getByRole('button', { name: 'Stay unencrypted' });
  await name.or(stay).first().waitFor();
  if (await stay.isVisible()) await stay.click();
  await name.fill('matus');
  await page.locator('input[name="new-password"]').fill(Box.Password);
  await page.locator('input[name="confirm-password"]').fill(Box.Password);
  await page.getByRole('button', { name: 'Set the password' }).click();
  await page.getByText(Box.Key.repeat(32)).first().waitFor();
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByRole('heading', { name: 'Keep the spare key' }).waitFor({ state: 'detached' });
  await page.getByRole('button', { name: /^(Not now|Continue)$/ }).click();
}

const sizeOf = (button: Locator): Promise<string> =>
  button.evaluate((element) => `${(element as HTMLElement).offsetHeight} ${getComputedStyle(element).fontSize}`);

const arrivals = (page: Page): Promise<Arrival[]> => page.evaluate(() => (window as unknown as Watched).arrivals);

for (const at of [Box.Https, Box.Http]) {
  await check(`the desktop takes the page's place under the cells, never on an empty page (${at})`, async () => {
    const { page } = await newBox(at);
    await toLastStep(page);
    await page.getByRole('heading', { name: 'Welcome home' }).waitFor();
    assert.deepEqual(await arrivals(page), [{ covered: true, desktop: '1' }]);
    await page.waitForFunction(() => document.querySelector<HTMLElement>('canvas.wizard-wipe')?.hidden === true);
    await page.close();
  });
}

await check('the cells clear while the page\'s animations are paused', async () => {
  const { page } = await newBox(Box.Https);
  const devtools = await page.context().newCDPSession(page);
  await devtools.send('Animation.enable');
  await devtools.send('Animation.setPlaybackRate', { playbackRate: 0 });
  await toLastStep(page);
  await page.getByTestId('desktop-ready').waitFor({ timeout: 10_000 });
  await page.waitForFunction(() => document.querySelector<HTMLElement>('canvas.wizard-wipe')?.hidden === true);
  await page.close();
});

await check('on plain http the first button goes to the encrypted page to sign in', async () => {
  const { page, signIns } = await newBox(Box.Http);
  await toLastStep(page);
  const link = page.getByRole('link', { name: 'Sign in', exact: true });
  await link.waitFor();
  assert.equal(await link.getAttribute('href'), `${Box.Https}/?signin=`);
  assert.equal(signIns(), 0, 'sent the password to LosOS Login over http');
  // The spare key stays the way on for whoever wants to stay here.
  const stay = page.getByRole('button', { name: "Let's go" });
  assert.equal(await sizeOf(link), await sizeOf(stay), 'the two buttons differ in size');
  await stay.click();
  await page.getByTestId('tour').waitFor();
  assert.equal(await page.evaluate(() => sessionStorage.getItem('losos-token')), Box.Key.repeat(32));
  await page.close();
});

await check('a session the box is too busy to name is asked for again, not given up', async () => {
  const { page, signIns } = await newBox(Box.Https, [502, 200]);
  await toLastStep(page);
  await page.getByTestId('desktop-ready').waitFor({ timeout: 10_000 });
  const go = page.getByRole('button', { name: "Let's go" });
  assert.notEqual(await go.evaluate((button) => getComputedStyle(button).backgroundColor), 'rgba(0, 0, 0, 0)');
  assert.equal(await page.getByTestId('desktop-spare-key').count(), 0);
  assert.equal(signIns(), 1, 'signed in twice');
  assert.equal(await page.evaluate(() => sessionStorage.getItem('losos-token')), null);
  await page.close();
});

await browser.close();
close();
finish();
