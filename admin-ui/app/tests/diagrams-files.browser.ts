/* LosOS Diagrams' files: a JSON Canvas file from Obsidian opened and saved
 * with the keys this page does not know, the SVG and PNG pictures, a
 * diagram opened from LosOS Cloud and saved back on the version it read,
 * and the machine cards beside a fake /api/vms. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { type CanvasDoc, card, download, edges, fresh, json, nodes, obsidian, openDiagrams, place } from './diagrams-page.ts';
import { launch, runner, serve, stash } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const open = (o?: Parameters<typeof openDiagrams>[2]) => openDiagrams(browser, origin, o);

async function openWeek(page: Page) {
  await page.getByTestId('open-file').setInputFiles(await stash('week.canvas', JSON.stringify(obsidian())));
  await card(page, 'Inbox').waitFor();
}

await check('an Obsidian Canvas file opens, and saves with every key it came with', async () => {
  const { page, clean } = await open();
  await openWeek(page);
  assert.strictEqual(await nodes(page).count(), 3);
  assert.strictEqual(await edges(page).count(), 1);
  await page.locator('[data-testid=diagram] [data-group-label]', { hasText: 'This week' }).waitFor();
  const saved = await download(page, 'file-download');
  assert.strictEqual(saved.name, 'week.canvas');
  const doc = (await Bun.file(saved.path).json()) as CanvasDoc;
  const a1 = doc.nodes.find((n) => n.id === 'a1')!;
  assert.strictEqual(a1['x-plugin-pin'], true, 'a card keeps its unknown key');
  assert.deepStrictEqual(a1.styleAttributes, { shape: 'pill', border: 'dashed' });
  assert.strictEqual(doc.nodes.find((n) => n.id === 'g0')!.color, '#2a9d8f');
  assert.strictEqual(doc.edges.find((e) => e.id === 'e1')!['x-plugin-weight'], 3, 'an arrow keeps its unknown key');
  assert.deepStrictEqual(doc['x-plugin-doc'], { version: 2 }, 'the document keeps its unknown key');
  await clean();
});

await check('the picture comes out as SVG and as PNG', async () => {
  const { page, clean } = await open();
  await openWeek(page);
  const svg = await download(page, 'file-svg');
  assert.strictEqual(svg.name, 'week.svg');
  const text = await Bun.file(svg.path).text();
  assert.match(text, /^<svg[^>]+xmlns="http:\/\/www.w3.org\/2000\/svg"/);
  assert.match(text, /Inbox/);
  assert.doesNotMatch(text, /var\(--/, 'colours are resolved, not tokens');
  const png = await download(page, 'file-png');
  assert.strictEqual(png.name, 'week.png');
  const bytes = await Bun.file(png.path).bytes();
  assert.strictEqual(new TextDecoder().decode(bytes.subarray(1, 4)), 'PNG');
  assert.ok(bytes.length > 2000, `a real picture: ${bytes.length} bytes`);
  await clean();
});

await check('a new diagram over an open one offers the old one back', async () => {
  const { page, clean } = await open();
  await openWeek(page);
  await fresh(page);
  await page.getByRole('button', { name: 'Bring the old one back' }).click();
  await card(page, 'Inbox').waitFor();
  assert.strictEqual(await nodes(page).count(), 3);
  await clean();
});

/* LosOS Cloud in memory: a folder with a diagram and a note, ETags that
 * change on every write, ifMatch and ifNew as the real API checks them. */
function fakeCloud() {
  const files = new Map([
    ['Diagrams/plan.canvas', { text: JSON.stringify(obsidian()), etag: 'v1' }],
    ['Diagrams/notes.md', { text: '# notes', etag: 'n1' }],
  ]);
  const puts: { path: string | null; ifMatch: string | null; ifNew: string | null }[] = [];
  let n = 1;
  const entry = (path: string) => ({ id: 7, path, name: path.slice(path.lastIndexOf('/') + 1), dir: false, size: files.get(path)!.text.length, mtime: 0, etag: files.get(path)!.etag });
  const routes = async (page: Page) => {
    await page.route('**/cloud/api/me', (route) => json(route, 200, { login: 'matus', name: 'Matus' }));
    await page.route('**/cloud/api/collab/doc?*', (route) => json(route, 404, { code: 'notFound' }));
    await page.route('**/cloud/api/files?*', (route) => {
      const path = new URL(route.request().url()).searchParams.get('path') ?? '';
      const entries = path === '' ? [{ path: 'Diagrams', name: 'Diagrams', dir: true, size: 0, mtime: 0, etag: 'd' }] : [...files.keys()].filter((p) => p.startsWith(path + '/')).map(entry);
      return json(route, 200, { folder: { path }, entries });
    });
    await page.route('**/cloud/api/files/content?*', (route) => {
      const u = new URL(route.request().url()).searchParams;
      const path = u.get('path')!;
      if (route.request().method() === 'GET') {
        const f = files.get(path);
        return f ? route.fulfill({ status: 200, contentType: 'application/json', headers: { ETag: `"${f.etag}"` }, body: f.text }) : json(route, 404, { code: 'notFound' });
      }
      puts.push({ path, ifMatch: u.get('ifMatch'), ifNew: u.get('ifNew') });
      const there = files.get(path);
      if (u.get('ifNew') && there) return json(route, 412, { code: 'exists' });
      if (u.get('ifMatch') && (!there || there.etag !== u.get('ifMatch'))) return json(route, 412, { code: 'changed' });
      files.set(path, { text: route.request().postData()!, etag: 'v' + ++n });
      return json(route, 200, entry(path));
    });
  };
  return { files, puts, routes };
}

await check('LosOS Cloud: a diagram opens from ?file= and Ctrl+S saves it back on its version', async () => {
  const cloud = fakeCloud();
  const { page, clean } = await open({ routes: cloud.routes, query: 'file=' + encodeURIComponent('Diagrams/plan.canvas') });
  await card(page, 'Inbox').waitFor();
  assert.strictEqual(await page.getByTestId('diagram-name').inputValue(), 'plan');
  await place(page, 'tool-text', 260, 420, 'Added on the box');
  await page.keyboard.press('Control+s');
  await page.getByText(/Saved plan in LosOS Cloud/).first().waitFor();
  assert.deepStrictEqual(cloud.puts[0], { path: 'Diagrams/plan.canvas', ifMatch: 'v1', ifNew: null });
  const written = JSON.parse(cloud.files.get('Diagrams/plan.canvas')!.text) as CanvasDoc;
  assert.ok(written.nodes.some((x) => x.text === 'Added on the box'));
  assert.strictEqual(written['x-plugin-doc'].version, 2);
  await clean();
});

await check('LosOS Cloud: the dialog lists folders and diagrams only, and a new name is a new file', async () => {
  const cloud = fakeCloud();
  const { page, clean } = await open({ routes: cloud.routes });
  await page.getByTestId('file-menu').click();
  await page.getByTestId('cloud-open').click();
  const dialog = page.getByRole('dialog', { name: 'Open from LosOS Cloud' });
  await dialog.getByRole('button', { name: 'Diagrams', exact: true }).click();
  await dialog.getByRole('button', { name: 'plan.canvas' }).waitFor();
  assert.strictEqual(await dialog.getByRole('button', { name: 'notes.md' }).count(), 0, 'a note is not a diagram');
  await dialog.getByRole('button', { name: 'plan.canvas' }).click();
  await card(page, 'Inbox').waitFor();
  await page.getByTestId('file-menu').click();
  await page.getByRole('menuitem', { name: 'Save to LosOS Cloud as…' }).click();
  const save = page.getByRole('dialog', { name: 'Save to LosOS Cloud' });
  await save.getByRole('textbox').fill('copy');
  await save.getByTestId('cloud-save').click();
  await save.waitFor({ state: 'detached' });
  assert.deepStrictEqual(cloud.puts.at(-1), { path: 'Diagrams/copy.canvas', ifMatch: null, ifNew: '1' });
  await clean();
});

await check('Machines: an ordered machine is a card that shows its replicas', async () => {
  const vms = {
    available: true,
    catalogue: { images: [{ id: 'debian-13', name: 'Debian 13' }] },
    listings: [],
    account: { purchases: [{ id: 'ord_1', kind: 'vm', status: 'paid', vm: { image: 'debian-13', name: 'web', address: '10.42.0.7', created: 0, halted: false } }], uploads: [] },
    machines: [{ order_id: 'ord_1', replicas: [{ name: 'web-0', status: 'Running' }, { name: 'web-1', status: 'Preparing' }] }],
  };
  const { page, clean } = await open({ routes: (p) => p.route('**/api/vms', (route) => json(route, 200, vms)) });
  await fresh(page);
  await page.getByTestId('tool-machine').click();
  await page.getByTestId('machine-ord_1').click();
  const p = await page.getByTestId('diagram-wrap').boundingBox();
  await page.mouse.click(p!.x + 300, p!.y + 260);
  const replicas = page.getByTestId('machine-replicas');
  await replicas.waitFor();
  assert.match(await replicas.innerText(), /web-0[\s\S]*Running/);
  assert.match(await replicas.innerText(), /web-1[\s\S]*Preparing/);
  await clean();
});

await browser.close();
closeServer();
finish();
