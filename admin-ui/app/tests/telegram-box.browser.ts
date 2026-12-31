/* A box's own pages, opened from the LosOS app in Telegram
 * (src/telegram/on-box.ts): its back button, its colours, and the way to
 * another box. In any other browser none of it is there. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { shoot, telegram, tell } from './telegram-page.ts';

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

const phone = { viewport: { width: 390, height: 760 }, deviceScaleFactor: 2, locale: 'en-GB' };

const menu = async (page: Page) => {
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByTestId('signed-in-as').click();
  await page.getByTestId('sign-out').waitFor();
};

await check('Telegram has the page\'s colour, its way back and Switch box', async () => {
  const context = await browser.newContext(phone);
  const posted = await telegram(context, origin);
  const said = (event: string) => posted.filter((one) => one.event === event).map((one) => one.data);
  const page = await context.newPage();
  await shellRoutes(page);
  await page.goto(`${origin}/#telegram`);
  await page.getByTestId('overview-greeting').waitFor();
  assert.equal(new URL(page.url()).hash, '');
  assert.deepEqual(said('web_app_set_header_color'), [{ color: '#f3f5f7' }]);
  assert.deepEqual(said('web_app_setup_settings_button'), [{ is_visible: true }]);
  assert.deepEqual(said('web_app_setup_back_button'), [{ is_visible: false }]);
  await shoot(page, 'box-overview');

  await page.evaluate(() => {
    history.pushState(null, '', '/storage');
    dispatchEvent(new PopStateEvent('popstate'));
  });
  await page.waitForFunction(() => location.pathname === '/storage');
  await page.waitForTimeout(100);
  assert.deepEqual(said('web_app_setup_back_button').at(-1), { is_visible: true });
  await tell(page, 'back_button_pressed');
  await page.waitForFunction(() => location.pathname === '/');

  await menu(page);
  await shoot(page, 'box-menu');
  assert.equal(await page.getByTestId('switch-box').getAttribute('href'), 'https://losos.dasmat.us/telegram/#switch');
  await context.close();
});

await check('a Telegram that keeps its bridge from the box still has Switch box', async () => {
  const context = await browser.newContext(phone);
  const page = await context.newPage();
  await shellRoutes(page);
  await page.goto(`${origin}/#telegram`);
  await page.getByTestId('overview-greeting').waitFor();
  await page.reload();
  await page.getByTestId('overview-greeting').waitFor();
  await menu(page);
  await page.getByTestId('switch-box').waitFor();
  await context.close();
});

await check('after LosOS Login, which drops the mark, Telegram still has its buttons', async () => {
  const context = await browser.newContext(phone);
  const posted = await telegram(context, origin);
  const page = await context.newPage();
  await shellRoutes(page);
  await page.goto(origin);
  await page.getByTestId('overview-greeting').waitFor();
  assert.ok(posted.some((one) => one.event === 'web_app_setup_settings_button'));
  await context.close();
});

await check('a browser has no Switch box', async () => {
  const context = await browser.newContext(phone);
  const page = await context.newPage();
  await shellRoutes(page);
  await page.goto(origin);
  await page.getByTestId('overview-greeting').waitFor();
  await menu(page);
  assert.equal(await page.getByTestId('switch-box').count(), 0);
  await context.close();
});

await browser.close();
await close();
finish();
