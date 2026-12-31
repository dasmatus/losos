/* Presenting in the LosOS app (src-tauri/src/slides.rs). The app itself
 * is not here: the page is told that it is in one, and the browser's own
 * window stands in for the one the app puts on the other screen.
 *
 * What is checked: the page asks for an empty window at once and keeps
 * the presenter view, asks nobody to fill the screen, and tells the app
 * when it is over; with one screen, where the app opens no window, the
 * slides fill the page's own. */

import type { BrowserContext } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { paperCloud } from './paper-cloud.ts';

interface AppPage {
  __asked: string[];
  __over: number;
}

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

const deck = '<Slide layout="title">\n# Trip plan\n</Slide>\n\n<Slide layout="content">\n## Route\n</Slide>\n';

/** The app around the page, with a second screen for the slides or not. */
const inApp = (context: BrowserContext, second: boolean) =>
  context.addInitScript((opens) => {
    const own = window as unknown as AppPage;
    Object.assign(window, { __asked: [], __over: 0 });
    const native = window.open.bind(window);
    let side: Window | null = null;
    window.open = (url, name, features) => {
      own.__asked.push(String(url));
      side = opens ? native(url, name, features) : null;
      return side;
    };
    const slidesOver = () => {
      own.__over += 1;
      side?.close();
    };
    Object.assign(window, { __LOSOS_APP__: { setUp: true, slidesOver } });
  }, second);

await check('the app gives the slides a window, and the page keeps the presenter view', async () => {
  const { page, context, errors } = await openPaper('Trip.slides', deck, { routes: (c) => inApp(c, true) });
  await page.getByTestId('paper-filmstrip').locator('button').nth(1).waitFor();
  const opened = context.waitForEvent('page');
  await page.getByTestId('paper-present').click();
  const slides = await opened;
  await page.locator('[data-layout=carried]').getByTestId('present-speaker').waitFor();
  // Nothing to move or click: the window is on its screen already.
  assert.equal(await page.getByTestId('present-waiting').count(), 0);
  assert.equal(await page.evaluate(() => document.fullscreenElement === null), true);
  await page.keyboard.press('Home');
  await slides.getByRole('heading', { name: 'Trip plan' }).waitFor();
  await page.keyboard.press('Escape');
  await page.getByTestId('paper-presenter').waitFor({ state: 'detached' });
  const said = await page.evaluate(() => ({ asked: (window as unknown as AppPage).__asked, over: (window as unknown as AppPage).__over }));
  assert.deepEqual(said, { asked: ['about:blank'], over: 1 });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('with one screen the app opens nothing and the slides fill it', async () => {
  const { page, context, errors } = await openPaper('Trip.slides', deck, { routes: (c) => inApp(c, false) });
  await page.getByTestId('paper-filmstrip').locator('button').nth(1).waitFor();
  await page.getByTestId('paper-present').click();
  await page.locator('[data-layout=alone]').waitFor();
  await page.waitForFunction(() => document.fullscreenElement !== null);
  assert.equal(await page.getByTestId('present-speaker').count(), 0);
  await page.keyboard.press('Escape');
  await page.getByTestId('paper-presenter').waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await close();
closeRooms();
finish();
