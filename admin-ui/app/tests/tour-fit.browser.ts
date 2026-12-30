/* The Repos step's picture (src/tour/repos-scene.tsx) in every language:
 * no text runs into the next one, and the board holds its cards and their
 * text. Slovak has the longest words. The bundle and the stubbed API are
 * those of tour.browser.ts. */
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { tour, tourBox } from './tour-box.ts';
import { FULL } from './tour-fixtures.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openApp } = tourBox(browser, origin);

console.log('the Repos step fits its text');

for (const locale of ['en-US', 'sk-SK', 'de-DE']) {
  await check(`the Repos step fits in ${locale}`, async () => {
    const { page, context } = await openApp({ box: FULL, reducedMotion: 'reduce', locale });
    await tour(page).waitFor({ timeout: 5000 });
    await tour(page).getByText(/^1 \D+ 14$/).waitFor({ timeout: 5000 });
    await tour(page).locator('button.size-2').nth(3).click();
    await tour(page).locator('svg').first().getByText('9f2a6d0').waitFor({ timeout: 3000 });
    const { overlaps, out } = await tour(page).locator('svg').first().evaluate(async (svg) => {
      await document.fonts.ready;
      const scene = svg.querySelector(':scope > g:last-of-type')!;
      const board = scene.querySelector('rect.fill-sunk')!.getBoundingClientRect();
      const boxes = [...scene.querySelectorAll('text')].map((el) => ({ text: el.textContent!, box: el.getBoundingClientRect() }));
      const beside = boxes.flatMap((a) => boxes.filter((b) => b.box.left > a.box.left && b.box.left < a.box.right + 4 && b.box.top < a.box.bottom - 3 && b.box.bottom > a.box.top + 3).map((b) => `${a.text} / ${b.text}`));
      const drawn = [...boxes, ...[...scene.querySelectorAll('rect[rx="5"]')].map((el) => ({ text: 'a card', box: el.getBoundingClientRect() }))];
      return { overlaps: beside, out: drawn.filter(({ text, box }) => box.right > board.right - (text === 'a card' ? 6 : 12)).map(({ text }) => text) };
    });
    assert.deepEqual(overlaps, [], 'texts drawn over each other');
    assert.deepEqual(out, [], 'past the edge of the board or of its card');
    await context.close();
  });
}

await browser.close();
await close();
finish();
