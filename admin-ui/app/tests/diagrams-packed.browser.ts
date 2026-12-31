/* LosOS Diagrams' packed files, .canvasx: the one it saves and downloads
 * unless asked for a .canvas, with the pictures of its cards inside. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { fakeCloud, type Packed, redPng } from './diagrams-cloud.ts';
import { type CanvasDoc, card, download, openDiagrams, place } from './diagrams-page.ts';
import { launch, runner, serve, stash } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const picture = (file: string) => ({ id: 'p1', type: 'file', file, x: 0, y: 0, width: 200, height: 200 });
const canvas = (file: string) => JSON.stringify({ nodes: [picture(file)], edges: [] }, null, 2);
const read = async (path: string) => JSON.parse(await Bun.file(path).text()) as Packed;

/** The picture on the card, once the browser has drawn it. */
async function drawn(page: Page): Promise<string> {
  const image = page.locator('[data-testid=diagram] img.dg-file-img');
  await image.waitFor();
  await page.waitForFunction(() => (document.querySelector<HTMLImageElement>('img.dg-file-img')?.naturalWidth ?? 0) > 0);
  return (await image.getAttribute('src'))!;
}

async function openWeek(page: Page) {
  const week: Packed = { document: canvas('media/dog.png'), media: [{ name: 'dog.png', mime: 'image/png', data: redPng() }] };
  await page.getByTestId('open-file').setInputFiles(await stash('week.canvasx', JSON.stringify(week)));
}

async function saveAs(page: Page, name: string) {
  await page.getByTestId('file-menu').click();
  await page.getByRole('menuitem', { name: 'Save to LosOS Cloud as…' }).click();
  const save = page.getByRole('dialog', { name: 'Save to LosOS Cloud' });
  if (name !== '') await save.getByRole('textbox').fill(name);
  await save.getByTestId('cloud-save').click();
  await save.waitFor({ state: 'detached' });
}

await check('a .canvasx from this computer opens with its pictures, and saves with them', async () => {
  const cloud = fakeCloud();
  const { page, clean } = await openDiagrams(browser, origin, { routes: cloud.routes });
  await openWeek(page);
  assert.match(await drawn(page), /^data:image\/png;base64,/);
  assert.strictEqual(await page.getByTestId('diagram-name').inputValue(), 'week');

  const saved = await download(page, 'file-download');
  assert.strictEqual(saved.name, 'week.canvasx');
  assert.deepStrictEqual((await read(saved.path)).media.map((one) => one.name), ['dog.png']);

  await saveAs(page, '');
  assert.strictEqual(cloud.puts[0]!.path, 'week.canvasx');
  assert.strictEqual(cloud.puts[0]!.pack, false, 'the page had the only copy of the picture, so it sent the packed file');
  const kept = JSON.parse(cloud.files.get('week.canvasx')!.text) as Packed;
  assert.strictEqual(kept.media[0]!.data, redPng());
  await page.waitForFunction(() => document.querySelector('img.dg-file-img')?.getAttribute('src') === '/cloud/api/office/media/7/dog.png');
  await drawn(page);
  await clean();
});

await check('a .canvasx in LosOS Cloud opens and saves as one file', async () => {
  const cloud = fakeCloud();
  const media = [{ name: 'cat.png', mime: 'image/png', data: redPng() }];
  cloud.files.set('Diagrams/pets.canvasx', { text: JSON.stringify({ document: canvas('media/cat.png'), media }), etag: 'p1' });
  const { page, clean } = await openDiagrams(browser, origin, { routes: cloud.routes, query: 'file=' + encodeURIComponent('Diagrams/pets.canvasx') });
  assert.strictEqual(await drawn(page), '/cloud/api/office/media/7/cat.png');
  await place(page, 'tool-text', 260, 520, 'Feed at six');
  await page.keyboard.press('Control+s');
  await page.getByText(/Saved pets in LosOS Cloud/).first().waitFor();
  assert.deepStrictEqual(cloud.puts[0], { path: 'Diagrams/pets.canvasx', ifMatch: 'p1', ifNew: null, pack: true, from: 'Diagrams/pets.canvasx' });
  const kept = JSON.parse(cloud.files.get('Diagrams/pets.canvasx')!.text) as Packed;
  assert.ok((JSON.parse(kept.document) as CanvasDoc).nodes.some((node) => node.text === 'Feed at six'));
  assert.strictEqual(kept.media.length, 1);

  const plain = await download(page, 'file-download-plain');
  assert.strictEqual(plain.name, 'pets.canvas');
  assert.strictEqual(((await Bun.file(plain.path).json()) as CanvasDoc).nodes.length, 2);
  await page.getByText(/A \.canvas file does not hold the pictures/).first().waitFor();
  await clean();
});

await check('a file that is no diagram is named as such, and the diagram on screen stays', async () => {
  const cloud = fakeCloud();
  const { page, clean } = await openDiagrams(browser, origin, { routes: cloud.routes });
  await openWeek(page);
  await drawn(page);
  await page.getByTestId('open-file').setInputFiles(await stash('broken.canvasx', 'not a package'));
  await page.getByText('That file is not a .canvasx or .canvas file.').first().waitFor();
  await drawn(page);
  await clean();
});

await check('without LosOS Cloud a diagram downloads as .canvas', async () => {
  const { page, clean } = await openDiagrams(browser, origin);
  await place(page, 'tool-text', 260, 420, 'Alone');
  await card(page, 'Alone').waitFor();
  assert.match((await download(page, 'file-download')).name, /\.canvas$/);
  await openWeek(page);
  await page.getByText(/LosOS Cloud packs and opens \.canvasx files/).first().waitFor();
  await clean();
});

await browser.close();
closeServer();
finish();
