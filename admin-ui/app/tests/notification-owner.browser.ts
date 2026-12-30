/* Two people on one browser: the bell shows each their own history
 * (src/lib/notification-owner.ts), also when the box takes its time to say
 * who is here, and the list from before it was anybody's is gone. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, SHELL_ME, shellRoutes } from './harness.ts';
import { toursSeen } from './tours-seen';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
await toursSeen(context);

const history = (title: string) =>
  JSON.stringify({
    dnd: false,
    entries: [{ id: title, title, source: 'person', tone: 'info', at: Date.now(), read: false, dismissed: false, queued: false }],
  });
const first = await context.newPage();
await shellRoutes(first);
await first.goto(origin);
await first.evaluate(
  ([everyone, eva]) => {
    localStorage.setItem('losos.notificationCentre.v1', everyone as string);
    localStorage.setItem('losos.notificationCentre.v2.person:eva', eva as string);
  },
  [history('From everyone'), history('For Eva')],
);
await first.close();

async function signedIn(name: string, afterMs = 0): Promise<Page> {
  const page = await context.newPage();
  await shellRoutes(page, { ...SHELL_ME, name });
  await page.route('**/api/me', async (route) => {
    await Bun.sleep(afterMs);
    await route.fulfill({ json: { ...SHELL_ME, name } }).catch(() => undefined);
  });
  await page.goto(`${origin}/`);
  await page.getByTestId('notification-bell').click();
  await page.getByTestId('notification-panel').waitFor();
  return page;
}
const listed = (page: Page) => page.locator('[data-notification-entry]').evaluateAll((rows) => rows.map((row) => row.getAttribute('data-notification-entry')));

await check('another person on this browser sees none of it', async () => {
  const page = await signedIn('matus');
  assert.deepEqual(await listed(page), []);
  assert.equal(await page.evaluate(() => localStorage.getItem('losos.notificationCentre.v1')), null);
  await page.close();
});

await check('a person whose name comes late still gets their own', async () => {
  const page = await signedIn('eva', 1500);
  // The shell opens before the name is known; the last person's stay hidden.
  assert.deepEqual(await listed(page), []);
  await page.locator('[data-notification-entry]').first().waitFor();
  assert.deepEqual(await listed(page), ['For Eva']);
  await page.close();
});

await browser.close();
await close();
finish();
