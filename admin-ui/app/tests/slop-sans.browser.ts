/* The web UI's typeface (src/styles/type.css): its three weights load under
 * the page's policy, in the sandboxed frames too, and the red line is drawn
 * under a stock phrase on the screen, typed or read, and not in print. */
import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

async function open(path: string): Promise<Page> {
  const page = await browser.newPage({ viewport: { width: 1000, height: 600 } });
  await shellRoutes(page);
  await page.goto(`${origin}${path}`, { waitUntil: 'networkidle' });
  return page;
}

/** The weights the page has a face for and could load. */
const weights = (page: Page) =>
  page.evaluate(async () => {
    const loaded = await Promise.all(['400', '500', '600'].map((w) => document.fonts.load(`${w} 16px "Slop Sans"`)));
    return loaded.flat().map((face) => face.weight);
  });

/** Whether any pixel under `words` is the line's red. */
async function red(page: Page, words: string, weight: string, typed = false): Promise<boolean> {
  await page.evaluate(
    ([text, bold, editable]) => {
      const line = document.createElement('p');
      line.contentEditable = editable!;
      line.id = 'line';
      line.textContent = text!;
      Object.assign(line.style, { position: 'fixed', inset: '0', zIndex: '9999', background: '#fff', color: '#000', fontWeight: bold });
      document.body.replaceChildren(line);
    },
    [words, weight, String(typed)],
  );
  const png = (await page.locator('#line').screenshot({ caret: 'hide' })).toString('base64');
  return page.evaluate(async (data) => {
    const picture = new Image();
    picture.src = `data:image/png;base64,${data}`;
    await picture.decode();
    const canvas = new OffscreenCanvas(picture.width, picture.height);
    const context = canvas.getContext('2d')!;
    context.drawImage(picture, 0, 0);
    const { data: pixels } = context.getImageData(0, 0, picture.width, picture.height);
    for (let at = 0; at < pixels.length; at += 4) {
      if (pixels[at]! > 200 && pixels[at + 1]! < 140 && pixels[at + 2]! < 140) return true;
    }
    return false;
  }, png);
}

for (const path of ['/', '/widget-frame/', '/app-frame/']) {
  await check(`${path} loads the three weights`, async () => {
    const page = await open(path);
    assert.deepEqual(await weights(page), ['100 400', '500', '600 900']);
    await page.close();
  });
}

await check('a sandboxed frame loads them from its own origin', async () => {
  const page = await open('/');
  await page.evaluate(() => {
    const frame = document.createElement('iframe');
    frame.setAttribute('sandbox', 'allow-scripts');
    frame.src = '/widget-frame/';
    document.body.replaceChildren(frame);
  });
  const handle = await page.waitForSelector('iframe');
  const frame = (await handle.contentFrame())!;
  await frame.waitForLoadState('networkidle');
  const loaded = await frame.evaluate(async () => (await document.fonts.load('16px "Slop Sans"')).length);
  assert.equal(loaded, 1);
  await page.close();
});

for (const weight of ['400', '500', '600']) {
  await check(`a stock phrase is underlined at ${weight} typed or read, plain words are not`, async () => {
    const page = await open('/');
    await weights(page);
    assert.equal(await red(page, 'Let that sink in.', weight), true);
    assert.equal(await red(page, 'Let that sink into the sand.', weight), false);
    assert.equal(await red(page, 'Let that sink in.', weight, true), true);
    await page.close();
  });
}

for (const path of ['/', '/widget-frame/', '/app-frame/']) {
  await check(`${path} prints without the red line`, async () => {
    const page = await open(path);
    await weights(page);
    await page.emulateMedia({ media: 'print' });
    const ligatures = await page.evaluate(() => {
      document.body.style.font = '16px "Slop Sans"';
      return getComputedStyle(document.body).fontVariantLigatures;
    });
    assert.equal(ligatures, 'no-contextual');
    await page.close();
  });
}

await browser.close();
await close();
finish();
