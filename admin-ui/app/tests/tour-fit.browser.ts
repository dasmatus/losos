/* The tour's pictures (src/tour/) in every language: on every step no text
 * runs into the next one or out of the picture, and the board of the Repos
 * step holds its cards and their text. The bundle and the stubbed API are
 * those of tour.browser.ts. */
import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { tour, tourBox, type AppBox } from './tour-box.ts';
import { ALL, EVA, FULL, MEMBER } from './tour-fixtures.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openApp } = tourBox(browser, origin);

console.log("the tour's pictures fit their text");

/* The texts of the step on screen that run into another on the same line,
 * or past the picture's edge. Text a scene has faded out is not on screen. */
const misfits = (page: Page) => tour(page).locator('svg').first().evaluate(async (svg) => {
  await document.fonts.ready;
  const shown = (el: Element | null): boolean => el === null || el === svg || (Number(el.getAttribute('opacity') ?? 1) > 0.05 && shown(el.parentElement));
  const edge = svg.getBoundingClientRect().right;
  const groups = [...svg.querySelectorAll(':scope > g')].filter((g) => !g.hasAttribute('clip-path'));
  const texts = groups.flatMap((g) => [...g.querySelectorAll('text')]).filter((el) => shown(el) && el.textContent!.trim() !== '')
    .map((el) => ({ text: el.textContent!, box: el.getBoundingClientRect() }));
  const beside = texts.flatMap((a) => texts.filter((b) => b.box.left > a.box.left && b.box.left < a.box.right + 2 && b.box.top < a.box.bottom - 4 && b.box.bottom > a.box.top + 4).map((b) => `${a.text} / ${b.text}`));
  return [...beside, ...texts.filter(({ box }) => box.right > edge - 8).map(({ text }) => `${text} / the edge`)];
});

/* What of the Repos step's board, its cards and their text, leaves the board. */
const outOfBoard = (page: Page) => tour(page).locator('svg').first().evaluate((svg) => {
  const scene = svg.querySelector(':scope > g:last-of-type')!;
  const board = scene.querySelector('rect.fill-sunk')!.getBoundingClientRect();
  const texts = [...scene.querySelectorAll('text')].map((el) => ({ text: el.textContent!, room: 12, box: el.getBoundingClientRect() }));
  const cards = [...scene.querySelectorAll('rect[rx="5"]')].map((el) => ({ text: 'a card', room: 6, box: el.getBoundingClientRect() }));
  return [...texts, ...cards].filter(({ box, room }) => box.top > board.top && box.right > board.left && box.right > board.right - room).map(({ text }) => text);
});

const tours: [string, AppBox, readonly string[]][] = [
  ['the owner', FULL, ALL],
  ['a member', { ...FULL, me: EVA, office: true }, MEMBER],
];

for (const locale of ['en-US', 'sk-SK', 'de-DE']) {
  for (const [who, box, titles] of tours) {
    await check(`every step of ${who}'s tour fits in ${locale}`, async () => {
      const { page, context } = await openApp({ box, tour: who === 'the owner' ? 'pending' : null, reducedMotion: 'reduce', locale });
      await tour(page).waitFor({ timeout: 5000 });
      await tour(page).getByText(new RegExp(`^1 \\D+ ${titles.length}$`)).waitFor({ timeout: 5000 });
      // The last step's own picture is a window over the page, so its texts do cross.
      for (const [i, title] of titles.slice(0, -1).entries()) {
        await tour(page).locator('button.size-2').nth(i).click();
        await page.waitForTimeout(100);
        assert.deepEqual(await misfits(page), [], `${title}: texts that do not fit`);
        if (title === 'Keep your code in Repos') assert.deepEqual(await outOfBoard(page), [], 'past the edge of the board or of its card');
      }
      await context.close();
    });
  }
}

await browser.close();
await close();
finish();
