/* LosOS Wiki, people's profile pages and Diagrams on a slow box: the page
 * or the choice before stays until the next can be drawn, and one seen
 * before is drawn at once. As no-waiting.browser.ts, for these three. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { answerRest } from './rest-box.ts';
import { waitsSoFar, watchWaits } from './waiting-watch.ts';
import { answerWalk } from './walk-box.ts';

enum Late {
  Ms = 300,
}

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

async function open(path: string) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await answerWalk(page, Late.Ms);
  await answerRest(page, Late.Ms);
  await watchWaits(page);
  await page.goto(origin + path);
  return { page, errors, context };
}

const main = (page: Page, text: string) => page.locator('main').getByText(text).first();

/** Go to a page as the browser's own buttons do, with nothing asked ahead. */
async function follow(page: Page, to: string): Promise<void> {
  await page.evaluate((path) => {
    history.pushState({}, '', path);
    dispatchEvent(new PopStateEvent('popstate', { state: {} }));
  }, to);
}

await check('the wiki, two profiles and Diagrams make nobody wait, the first time or the second', async () => {
  const { page, errors, context } = await open('/');
  await main(page, 'Plans.md').waitFor();
  await waitsSoFar(page);
  const places = [['/wikis', 'Pick a wiki'], ['/people/eva', 'Who has the ladder?'], ['/people/jana', 'Peas.'], ['/diagrams', 'Diagrams']] as const;
  for (const [to, text] of [...places, ...places]) {
    await follow(page, to);
    await main(page, text).waitFor();
    if (to === '/diagrams') await page.locator('[data-testid=diagram]').waitFor();
    const waited = await waitsSoFar(page);
    assert.deepEqual(waited, [], `${JSON.stringify(waited)} ${to} made the person wait`);
  }
  assert.deepEqual(errors, []);
  await context.close();
});

await check('in the wiki, the page before stays until the next is read', async () => {
  const { page, errors, context } = await open('/wikis');
  await main(page, 'Pick a wiki').waitFor();
  await waitsSoFar(page);
  await main(page, 'garden').click();
  await main(page, 'Start with the beds.').waitFor();
  assert.deepEqual(await waitsSoFar(page), [], 'the first wiki made the person wait');
  const still = await main(page, 'Planting').evaluate(async (link: HTMLElement) => {
    link.click();
    for (let frame = 0; frame < 5; frame += 1) await new Promise(requestAnimationFrame);
    return document.querySelector('main')?.textContent?.includes('Start with the beds.');
  });
  assert.equal(still, true, 'the page before was taken away');
  await main(page, 'Tomatoes go in late.').waitFor();
  for (const [name, text] of [['kitchen', 'Bean soup and bread.'], ['Bird notes', 'Robins'], ['garden', 'Start with the beds.']] as const) {
    await main(page, name).click();
    await main(page, text).waitFor();
    assert.deepEqual(await waitsSoFar(page), [], `${name} made the person wait`);
  }
  await page.locator('main input[type=search]').fill('tomatoes');
  await page.keyboard.press('Enter');
  await main(page, 'Tomatoes after the last frost.').waitFor();
  assert.deepEqual(await waitsSoFar(page), []);
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await close();
finish();
