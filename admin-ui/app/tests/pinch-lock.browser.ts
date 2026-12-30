/* Two fingers on the LosOS app's page on an iPhone: the page keeps its size
 * (src-tauri/src/frame.js, `locks`), and a photo in LosOS Cloud's viewer is
 * enlarged inside its own frame (src/components/zoom-area.tsx). Without the
 * lock the same fingers do enlarge the page, so the check can fail. */

import type { Page } from 'playwright';
import { open, shot, stop } from './app-frame.ts';
import assert from './assert.ts';
import { runner } from './harness.ts';

const { check, finish } = runner();

const picture = `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="768"><path fill="#1e5ac8" d="M0 0h1024v768H0z"/><path fill="#f0c030" d="M400 280h224v208H400z"/></svg>`;
const photos = {
  photos: [1, 2].map((id) => ({
    ...{ id, path: `trip-${id}.jpg`, name: `trip-${id}.jpg`, mime: 'image/jpeg', mtime: 1_700_000_000, size: 600, etag: `e${id}`, people: [] },
    ...{ taken: null, camera: null, lens: null, lat: null, lon: null, width: 1024, height: 768 },
  })),
  people: [],
  index: { total: 2, done: 2, faces: false, last: 1_700_000_000 },
};

/** Two fingers moved apart about a point, as the screen reports them. */
async function pinch(page: Page, at: { x: number; y: number }): Promise<void> {
  const screen = await page.context().newCDPSession(page);
  const fingers = (apart: number) => [-1, 1].map((side, id) => ({ x: at.x + side * apart, y: at.y, id }));
  await screen.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: fingers(30) });
  for (let apart = 35; apart <= 90; apart += 5) await screen.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: fingers(apart) });
  await screen.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  await page.waitForTimeout(300);
}
const enlarged = (page: Page) => page.evaluate(() => window.visualViewport?.scale ?? 0);

for (const locks of [false, true]) {
  await check(locks ? 'the locked page keeps its size' : 'an open page is enlarged by two fingers', async () => {
    const { page, close } = await open({ controls: 'none', width: 390, phone: true, locks });
    await pinch(page, { x: 195, y: 400 });
    const scale = await enlarged(page);
    assert.ok(locks ? scale === 1 : scale > 1.5, `the page is at ${scale}`);
    await close();
  });
}

await check('a photo is enlarged in its frame, and the next one starts fitted', async () => {
  const { page, close } = await open({ controls: 'none', width: 390, phone: true, locks: true });
  await page.route('**/cloud/api/**', (route) => route.fulfill({ contentType: 'image/svg+xml', body: picture }));
  await page.route('**/cloud/api/photos', (route) => route.fulfill({ json: photos }));
  await page.goto(`${new URL(page.url()).origin}/cloud/photos`);
  await page.getByRole('button', { name: 'trip-1.jpg' }).first().click();
  const frame = page.locator('[data-zoom-area]');
  await frame.locator('img').waitFor();
  await page.waitForTimeout(500);
  await shot(page, 'photo-fitted');
  const [around, before] = [await frame.boundingBox(), await frame.locator('img').boundingBox()];
  assert.ok(around !== null && before !== null);
  await pinch(page, { x: around.x + around.width / 2, y: around.y + around.height / 2 });
  await shot(page, 'photo-enlarged');
  const after = await frame.locator('img').boundingBox();
  assert.ok(after !== null && after.width > before.width * 2, `${before.width} to ${after?.width}`);
  assert.deepEqual(await frame.boundingBox(), around);
  assert.equal(await enlarged(page), 1);
  await page.getByRole('button', { name: 'Next' }).last().click();
  await page.waitForTimeout(300);
  assert.equal((await frame.locator('img').boundingBox())?.width, before.width);
  await close();
});

await stop();
finish();
