/* Charts in LosOS Office (src/mdx/chart-motion.ts, the editor's
 * paper/chart-view.ts, the presenter's paper/slide-face.tsx), in a real
 * browser under the admin page's CSP.
 *
 * What is checked: a chart with data is losos-mdx's SVG and draws in when
 * it is on screen; changing its values moves the marks to the new ones
 * and the file has them; Insert → Chart writes a chart with sample data;
 * a slide's chart draws in each time the slide is shown while presenting;
 * with reduced motion nothing animates and the chart is drawn at once;
 * and none of it adds a policy violation. The Cloud is stubbed
 * (paper-cloud.ts). */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { paperCloud } from './paper-cloud.ts';
import { caretAfter, roomHas } from './paper-place.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

const editor = (page: Page) => page.locator('[data-testid=paper-editor] .ProseMirror');
const violations = (page: Page) => page.evaluate(() => window.__violations);

/** The states `fig`'s `data-chart` passes through from now on, and
 * whether it ever had a running animation. */
async function watchStates(page: Page, selector: string) {
  await page.evaluate((sel) => {
    const w = window as unknown as { __states: string[]; __animated: boolean };
    w.__states = [];
    w.__animated = false;
    const seen = () => {
      const fig = document.querySelector<HTMLElement>(sel);
      if (fig === null) return;
      const s = fig.dataset['chart'] ?? '';
      if (w.__states.at(-1) !== s) w.__states.push(s);
      // Script animations only: a CSS transition of the selection is not the chart's.
      if (fig.getAnimations({ subtree: true }).some((a) => !(a instanceof CSSTransition) && !(a instanceof CSSAnimation))) w.__animated = true;
    };
    new MutationObserver(seen).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-chart'] });
    const tick = () => {
      seen();
      requestAnimationFrame(tick);
    };
    tick();
  }, selector);
}

async function states(page: Page): Promise<{ states: string[]; animated: boolean }> {
  return page.evaluate(() => {
    const w = window as unknown as { __states: string[]; __animated: boolean };
    return { states: w.__states, animated: w.__animated };
  });
}

const DOC = `# Sales

<Chart type="bar" data="Jan: 4; Feb: 7; Mar: 5" series="Shop" title="Sales by month" />

End here.
`;

const DECK = `<Slide layout="title">
# Results
</Slide>

<Slide layout="content">
## By month

<Chart type="line" data="Jan: 4; Feb: 7; Mar: 5" title="Sales" />
</Slide>
`;

console.log('office chart checks');

await check('a chart with data is drawn as SVG and draws in on screen', async () => {
  const { page, context, errors, room } = await openPaper('Sales.paper', DOC);
  const fig = editor(page).locator('figure.mdx-chart');
  await fig.locator('svg.mdx-chart-plot').waitFor();
  assert.equal(await fig.locator('rect.mdx-chart-bar').count(), 3);
  assert.equal(await fig.locator('.mdx-chart-legend li').textContent(), 'Shop');
  await page.waitForFunction(() => document.querySelector<HTMLElement>('.ProseMirror figure.mdx-chart')?.dataset['chart'] === 'drawn');
  assert.deepEqual(await violations(page), []);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('new values move the bars and land in the file', async () => {
  const { page, context, errors, room } = await openPaper('Sales.paper', DOC);
  const fig = editor(page).locator('figure.mdx-chart');
  await page.waitForFunction(() => document.querySelector<HTMLElement>('.ProseMirror figure.mdx-chart')?.dataset['chart'] === 'drawn');
  const before = await fig.locator('rect.mdx-chart-bar').nth(1).getAttribute('height');
  await watchStates(page, '.ProseMirror figure.mdx-chart');
  await fig.click();
  await page.getByLabel('Values').fill('Jan: 4; Feb: 2; Mar: 5');
  await roomHas(room, (t) => t.includes('data="Jan: 4; Feb: 2; Mar: 5"'), 'the new values were written');
  await page.waitForFunction(() => document.querySelector<HTMLElement>('.ProseMirror figure.mdx-chart')?.dataset['chart'] === 'drawn');
  const seen = await states(page);
  assert.ok(seen.states.includes('moving'), `states: ${seen.states.join(',')}`);
  assert.ok(seen.animated, 'the bars were animated');
  assert.notEqual(await fig.locator('rect.mdx-chart-bar').nth(1).getAttribute('height'), before);
  assert.deepEqual(await violations(page), []);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('Insert → Chart writes a chart with sample values', async () => {
  const { page, context, errors, room } = await openPaper('Sales.paper', DOC);
  await caretAfter(page, 'End here.');
  await page.getByTestId('paper-insert').click();
  await page.locator('[data-insert="chart"]').click();
  await roomHas(room, (t) => t.includes('<Chart data="Jan: 4; Feb: 7; Mar: 5; Apr: 9" type="bar" />'), 'the chart was written');
  await page.waitForFunction(() => document.querySelectorAll('.ProseMirror figure.mdx-chart svg').length === 2);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a slide draws its chart in each time it is shown', async () => {
  const { page, context, errors, room } = await openPaper('Results.slides', DECK);
  await page.getByTestId('paper-filmstrip').waitFor();
  await page.getByTestId('paper-present').click();
  const presenter = page.getByTestId('paper-presenter');
  await presenter.waitFor();
  await page.keyboard.press('Home');
  await presenter.getByRole('heading', { name: 'Results' }).waitFor();
  await watchStates(page, '[data-testid=present-stage] figure.mdx-chart');
  await page.keyboard.press('ArrowRight');
  await presenter.locator('[data-testid=present-stage] path.mdx-chart-line').waitFor();
  await page.waitForFunction(() => document.querySelector<HTMLElement>('[data-testid=present-stage] figure.mdx-chart')?.dataset['chart'] === 'drawn');
  const first = await states(page);
  assert.ok(first.states.includes('drawing') && first.animated, `states: ${first.states.join(',')}`);
  await page.keyboard.press('ArrowLeft');
  await presenter.getByRole('heading', { name: 'Results' }).waitFor();
  await watchStates(page, '[data-testid=present-stage] figure.mdx-chart');
  await page.keyboard.press('ArrowRight');
  await page.waitForFunction(() => document.querySelector<HTMLElement>('[data-testid=present-stage] figure.mdx-chart')?.dataset['chart'] === 'drawn');
  const again = await states(page);
  assert.ok(again.states.includes('drawing'), `states: ${again.states.join(',')}`);
  // The strip's pictures stay still.
  assert.equal(await page.locator('[data-testid=paper-filmstrip] figure.mdx-chart[data-chart]').count(), 0);
  await page.keyboard.press('Escape');
  assert.deepEqual(await violations(page), []);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('with reduced motion a chart is drawn at once and nothing moves', async () => {
  const { page, context, errors, room } = await openPaper('Sales.paper', DOC);
  await page.waitForFunction(() => document.querySelector<HTMLElement>('.ProseMirror figure.mdx-chart')?.dataset['chart'] === 'drawn');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await caretAfter(page, 'End here.');
  await watchStates(page, '.ProseMirror figure.mdx-chart:last-of-type');
  await page.getByTestId('paper-insert').click();
  await page.locator('[data-insert="chart"]').click();
  await page.waitForFunction(() => document.querySelectorAll('.ProseMirror figure.mdx-chart').length === 2);
  const fig = editor(page).locator('figure.mdx-chart').nth(1);
  assert.equal(await fig.getAttribute('data-chart'), 'drawn');
  await fig.click();
  await page.getByLabel('Values').fill('Jan: 9; Feb: 1; Mar: 5; Apr: 9');
  await roomHas(room, (t) => t.includes('data="Jan: 9; Feb: 1; Mar: 5; Apr: 9"'), 'the new values were written');
  const seen = await states(page);
  assert.ok(!seen.animated, 'nothing was animated');
  assert.ok(!seen.states.includes('drawing') && !seen.states.includes('moving'), `states: ${seen.states.join(',')}`);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await browser.close();
await close();
closeRooms();
finish();
