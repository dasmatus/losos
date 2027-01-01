/* Presenting from LosOS Office (src/cloud/office/present/), in a real
 * browser under the admin page's CSP.
 *
 * What is checked: people watching see the slide and nothing else, filling
 * the screen with no frame around it; with a second screen the slides go
 * to the bigger one and the speaker's view to the other, with the notes;
 * where the browser cannot choose the screen, the slides get a window to
 * move; and the keys work in both windows. */

import type { Locator, Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { paperCloud } from './paper-cloud.ts';
import { twoScreens } from './two-screens.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch({ whole: true });
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

const deck = `<Slide layout="title">
# Trip plan

Matus
</Slide>

<Slide layout="content">
## Gear

- Tent
- Stove

<Notes>
Mention the stove.
</Notes>
</Slide>

<Slide layout="content">
## Route
</Slide>
`;

/** Every line drawn around `box` or anything that holds a slide in it. */
const frames = (box: Locator) =>
  box.evaluate((root) => {
    const found: string[] = [];
    for (const el of [root, ...root.querySelectorAll('.paper-slide, .paper-thumb, .mdx-slide, .present-face')]) {
      const s = el.ownerDocument.defaultView!.getComputedStyle(el);
      const lines = [s.borderTopWidth, s.outlineStyle === 'none' ? '0px' : s.outlineWidth, s.borderTopLeftRadius];
      if (lines.some((l) => l !== '0px') || s.boxShadow !== 'none') found.push(`${el.className}: ${lines.join(' ')} ${s.boxShadow}`);
    }
    return found;
  });

async function present(page: Page) {
  await page.getByTestId('paper-filmstrip').locator('button').nth(2).waitFor();
  await page.getByTestId('paper-present').click();
  await page.getByTestId('paper-presenter').waitFor();
}

await check('one screen shows the slide alone, edge to edge', async () => {
  const { page, context, errors } = await openPaper('Trip.slides', deck);
  await page.setViewportSize({ width: 1280, height: 720 });
  await present(page);
  await page.keyboard.press('Home');
  const show = page.getByTestId('paper-presenter');
  await show.getByRole('heading', { name: 'Trip plan' }).waitFor();
  // The numbers of a list hang left of the text, outside the slide's own box.
  assert.equal(await show.locator('.mdx-slide').evaluate((el) => getComputedStyle(el).overflow), 'visible');
  assert.equal((await show.innerText()).replace(/\s+/g, ' ').trim(), 'Trip plan Matus');
  const box = await show.locator('.paper-show').boundingBox();
  assert.deepEqual(box, { x: 0, y: 0, width: 1280, height: 720 });
  assert.deepEqual(await frames(show.getByTestId('present-stage')), []);
  // N holds the speaker's view open over it, and lets it go.
  await page.keyboard.press('n');
  await show.getByTestId('present-next').getByText('Tent').waitFor();
  await page.keyboard.press('ArrowRight');
  await show.getByTestId('present-notes').getByText('Mention the stove.').waitFor();
  await page.keyboard.press('n');
  await show.getByTestId('present-speaker').waitFor({ state: 'detached' });
  await page.keyboard.press('Escape');
  await show.waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('no slide has a frame while it is written', async () => {
  const { page, context } = await openPaper('Trip.slides', deck);
  await page.getByTestId('paper-filmstrip').locator('.mdx-slide').nth(2).waitFor();
  for (const slide of await page.locator('.paper-slide').all()) assert.deepEqual(await frames(slide), []);
  for (const thumb of await page.locator('.paper-thumb').all()) assert.deepEqual(await frames(thumb), []);
  assert.equal(await page.locator('.paper-slide').count(), 3);
  assert.equal(await page.locator('.paper-thumb').count(), 3);
  await context.close();
});

await check('with a bigger second screen the slides go there and the speaker keeps the first', async () => {
  const { page, context, errors } = await openPaper('Trip.slides', deck, { routes: (c) => twoScreens(c, { follows: true }) });
  const opened = context.waitForEvent('page');
  await present(page);
  const speaker = await opened;
  assert.deepEqual(await page.evaluate(() => (window as unknown as { __asked: string[] }).__asked), ['HDMI-A-1']);
  await page.locator('[data-layout=placed]').waitFor();
  assert.equal(await page.getByTestId('present-speaker').count(), 0);
  // The keys move the slides from either window.
  await speaker.keyboard.press('Home');
  await page.getByTestId('present-stage').getByRole('heading', { name: 'Trip plan' }).waitFor();
  await page.keyboard.press('ArrowRight');
  await speaker.getByTestId('present-count').getByText('2 / 3').waitFor();
  await speaker.getByTestId('present-notes').getByText('Mention the stove.').waitFor();
  await speaker.getByTestId('present-next').getByText('Route').waitFor();
  // Its window is drawn in the page's own type and colours.
  const looks = (p: Page) => p.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--sunk'));
  assert.equal(await looks(speaker), await looks(page));
  // Escape closes the window as the key goes down, so letting it go may find none.
  await Promise.all([speaker.waitForEvent('close'), speaker.keyboard.press('Escape').catch(() => undefined)]);
  await page.getByTestId('paper-presenter').waitFor({ state: 'detached' });
  assert.deepEqual(await page.evaluate(() => window.__violations), []);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('where the browser cannot choose a screen, the slides get a window to move', async () => {
  const { page, context, errors } = await openPaper('Trip.slides', deck, { routes: (c) => twoScreens(c, { follows: false }) });
  const opened = context.waitForEvent('page');
  await present(page);
  const slides = await opened;
  await page.locator('[data-layout=carried]').waitFor();
  await page.getByTestId('present-waiting').waitFor();
  await page.keyboard.press('Home');
  await slides.getByRole('heading', { name: 'Trip plan' }).waitFor();
  assert.deepEqual(await frames(slides.getByTestId('present-stage')), []);
  // The first press fills the screen the window is on, the next moves on.
  await slides.getByTestId('present-stage').click();
  await page.getByTestId('present-waiting').waitFor({ state: 'detached' });
  assert.equal(await page.getByTestId('present-count').innerText(), '1 / 3');
  await slides.getByTestId('present-stage').click();
  await page.getByTestId('present-count').getByText('2 / 3').waitFor();
  await slides.close();
  await page.getByTestId('paper-presenter').waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await close();
closeRooms();
finish();
