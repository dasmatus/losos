/* LosOS Diagrams under two fingers: on the canvas they zoom the diagram
 * round the point between them, on the screen and on a touchpad (a wheel
 * with Ctrl, or Safari's gesture events), and nowhere on the page do they
 * enlarge the page. Another screen is still enlarged, so the check can fail. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { card, fresh, middle, nodes, openDiagrams, place } from './diagrams-page.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const enlarged = (page: Page) => page.evaluate(() => window.visualViewport?.scale ?? 0);
const zoom = async (page: Page) => Number.parseInt((await page.getByTestId('zoom-fit').textContent()) ?? '', 10);

/** Two fingers moved from `from` to `to` pixels either side of a point. */
async function pinch(page: Page, at: { x: number; y: number }, from: number, to: number) {
  const screen = await page.context().newCDPSession(page);
  const fingers = (apart: number) => [-1, 1].map((side, id) => ({ x: at.x + side * apart, y: at.y, id }));
  const [first] = fingers(from);
  // One finger, then the other, as hands do it.
  await screen.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [first!] });
  await screen.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: fingers(from) });
  for (let step = 1; step <= 10; step++) await screen.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: fingers(from + ((to - from) * step) / 10) });
  await screen.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  await page.waitForTimeout(200);
}

/** The same fingers as Safari tells them: `scale` grows to `to`. */
async function gesture(page: Page, selector: string, to: number) {
  return page.locator(selector).first().evaluate((el, last) => {
    const r = el.getBoundingClientRect();
    const say = (type: string, scale: number) => {
      const ev = Object.assign(new Event(type, { bubbles: true, cancelable: true }), { scale, clientX: r.x + r.width / 2, clientY: r.y + r.height / 2 });
      el.dispatchEvent(ev);
      return ev.defaultPrevented;
    };
    return [say('gesturestart', 1), say('gesturechange', (1 + last) / 2), say('gesturechange', last)];
  }, to);
}

/** Whether the page kept a wheel with Ctrl from the browser, over `selector`. */
async function wheelKept(page: Page, selector: string) {
  await page.evaluate(() => window.addEventListener('wheel', (ev) => document.documentElement.setAttribute('data-kept', String(ev.defaultPrevented)), { once: true }));
  await page.locator(selector).first().hover();
  await page.keyboard.down('Control');
  await page.mouse.wheel(0, -40);
  await page.keyboard.up('Control');
  await page.waitForTimeout(100);
  return page.evaluate(() => document.documentElement.getAttribute('data-kept'));
}

await check('two fingers on the screen zoom the diagram round their middle, not the page', async () => {
  const { page, clean } = await openDiagrams(browser, origin, { touch: true });
  await fresh(page);
  await place(page, 'tool-text', 400, 300, 'Here');
  const before = await middle(page, 'Here');
  const was = await zoom(page);
  // Both fingers on the card: it is neither moved nor dragged along.
  await pinch(page, before, 40, 80);
  const after = await middle(page, 'Here');
  assert.ok(Math.abs((await zoom(page)) - was * 2) <= 2, `zoomed from ${was} to ${await zoom(page)}`);
  assert.ok(Math.hypot(after.x - before.x, after.y - before.y) < 3, `the card went from ${JSON.stringify(before)} to ${JSON.stringify(after)}`);
  assert.strictEqual(await enlarged(page), 1);
  await pinch(page, before, 80, 40);
  assert.ok(Math.abs((await zoom(page)) - was) <= 2);
  assert.strictEqual(await nodes(page).count(), 1);
  await clean();
});

await check('two fingers on the panels and bars change nothing', async () => {
  const { page, clean } = await openDiagrams(browser, origin, { touch: true });
  const was = await zoom(page);
  for (const place of ['[data-testid=layers]', '[data-testid=tool-bar]', '[data-testid=file-menu]', 'nav']) {
    const b = (await page.locator(place).first().boundingBox())!;
    await pinch(page, { x: b.x + b.width / 2, y: b.y + b.height / 2 }, 20, 90);
    assert.strictEqual(await enlarged(page), 1, `the page after fingers on ${place}`);
    assert.strictEqual(await zoom(page), was, `the diagram after fingers on ${place}`);
  }
  await clean();
});

await check('a touchpad zooms the diagram, also over a card being written, and not the page', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await fresh(page);
  await place(page, 'tool-text', 400, 300, 'Here');
  const was = await zoom(page);
  assert.strictEqual(await wheelKept(page, '[data-testid=diagram]'), 'true');
  assert.ok((await zoom(page)) > was);
  for (const place of ['[data-testid=layers]', '[data-testid=tool-bar]', 'nav']) {
    const before = await zoom(page);
    assert.strictEqual(await wheelKept(page, place), 'true', `over ${place}`);
    assert.strictEqual(await zoom(page), before, `the diagram, over ${place}`);
  }
  await card(page, 'Here').dblclick();
  const before = await zoom(page);
  assert.strictEqual(await wheelKept(page, '.dg-editor'), 'true');
  assert.ok((await zoom(page)) > before, 'over the words being written');
  await clean();
});

await check('Safari\'s gesture events do the same', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  const was = await zoom(page);
  assert.deepStrictEqual(await gesture(page, '[data-testid=layers]', 2), [true, true, true]);
  assert.strictEqual(await zoom(page), was);
  assert.deepStrictEqual(await gesture(page, '[data-testid=diagram]', 2), [true, true, true]);
  assert.ok(Math.abs((await zoom(page)) - was * 2) <= 2, `zoomed from ${was} to ${await zoom(page)}`);
  await clean();
});

await check('another screen is the browser\'s to enlarge again', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await page.locator('nav a[href="/"]').first().click();
  await page.getByTestId('lab').waitFor({ state: 'detached' });
  assert.strictEqual(await wheelKept(page, 'nav'), 'false');
  assert.strictEqual(await page.evaluate(() => getComputedStyle(document.documentElement).touchAction), 'auto');
  await clean();
});

await browser.close();
closeServer();
finish();
