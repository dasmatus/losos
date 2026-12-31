/* The file an address of LosOS Diagrams names. Diagrams starts while a
 * pointer rests on a link to it and lives on between visits, so a file
 * picked in LosOS Cloud must open on every visit; one that cannot be read is
 * named in place of the canvas, and nothing is ever written over it. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { answerCloud } from './cloud-box.ts';
import { type CanvasDoc, card, json, nodes, obsidian, openDiagrams, place } from './diagrams-page.ts';
import { launch, routeWebSocket, runner, serve } from './harness.ts';
import { answerWalk } from './walk-box.ts';
import { yroom } from './yroom.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const drawing = (word: string) => JSON.stringify({ nodes: [{ id: word, type: 'text', text: word, x: 0, y: 0, width: 250, height: 60 }], edges: [] });
const texts: Record<string, string> = { 'one.canvas': drawing('First'), 'two.canvas': drawing('Second'), 'torn.canvas': '{ "nodes": [ { "id": "a", ' };

/** LosOS Cloud with the three files, and what was written to them. */
async function answerFiles(page: Page): Promise<string[]> {
  const written: string[] = [];
  const entry = (name: string, id: number) => ({ id: 40 + id, path: name, name, dir: false, size: texts[name]!.length, mtime: 1_700_000_000, etag: `e${id}`, mime: '', favorite: false });
  await page.route('**/cloud/api/files?**', (route) => json(route, 200, { folder: { ...entry('one.canvas', 0), path: '', name: '', dir: true }, entries: Object.keys(texts).map(entry) }));
  await page.route('**/cloud/api/collab/doc?**', (route) => json(route, 404, { code: 'notFound' }));
  await page.route('**/cloud/api/files/content?**', (route) => {
    const path = new URL(route.request().url()).searchParams.get('path')!;
    if (route.request().method() !== 'GET') written.push(path);
    return route.fulfill({ status: 200, contentType: 'application/json', headers: { ETag: '"e1"' }, body: texts[path]! });
  });
  return written;
}

/** The files of LosOS Cloud, reached from the box's first page. */
async function openFiles() {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  await answerWalk(page, 0);
  await answerCloud(page, 0);
  const written = await answerFiles(page);
  await page.goto(origin);
  await toFiles(page);
  return { page, written };
}

async function toFiles(page: Page) {
  await page.locator('nav a[href="/cloud/files"], nav a[href="/cloud/"], nav a[href="/cloud"]').first().click();
  await row(page, 'one.canvas').waitFor();
}

const row = (page: Page, name: string) => page.locator(`[data-entry="${name}"] a`, { hasText: name });

/** Rests on the row until Diagrams has started, then clicks it. */
async function pick(page: Page, name: string) {
  await row(page, name).hover();
  await page.waitForTimeout(1500);
  await row(page, name).click();
}

await check('each file picked in LosOS Cloud opens, however early Diagrams started', async () => {
  const { page, written } = await openFiles();
  await pick(page, 'one.canvas');
  await card(page, 'First').waitFor();
  assert.strictEqual(await page.getByTestId('diagram-title').innerText(), 'one');
  await toFiles(page);
  await pick(page, 'two.canvas');
  await card(page, 'Second').waitFor();
  assert.strictEqual(await card(page, 'First').count(), 0);
  assert.strictEqual(new URL(page.url()).search, '?file=two.canvas');
  assert.deepStrictEqual(written, []);
  await page.close();
});

await check('a file that cannot be read is named in place of the canvas, and left as it is', async () => {
  const { page, written } = await openFiles();
  await pick(page, 'torn.canvas');
  const notice = page.getByTestId('unopened');
  await notice.getByText('torn.canvas did not open').waitFor();
  assert.strictEqual(await page.getByTestId('diagram').count(), 0, 'no canvas to draw on');
  await page.keyboard.press('Control+s');
  await notice.getByRole('button', { name: 'Close' }).click();
  await page.getByTestId('diagram').waitFor();
  assert.strictEqual(new URL(page.url()).search, '', 'the address no longer names it');
  await place(page, 'tool-text', 300, 200, 'Mine');
  await page.waitForTimeout(500);
  assert.deepStrictEqual(written, []);
  await page.close();
});

await check('a diagram only this browser has can be had back after a file took its place', async () => {
  const { page } = await openFiles();
  await page.locator('nav a[href^="/diagrams"]').first().click();
  await place(page, 'tool-text', 300, 200, 'Only here');
  await toFiles(page);
  await pick(page, 'one.canvas');
  await card(page, 'First').waitFor();
  await page.getByRole('button', { name: 'Bring the old one back' }).click();
  await card(page, 'Only here').waitFor();
  assert.strictEqual(new URL(page.url()).search, '');
  await page.close();
});

/** Opens a diagram shared from another box, with something drawn before. */
async function openShared(room: ReturnType<typeof yroom>, first: 'diagram' | 'unopened') {
  const routes = async (page: Page) => {
    await page.addInitScript((text) => window.localStorage.setItem('losos-lab-last', text), drawing('Mine'));
    await page.route('**/cloud/api/me', (route) => json(route, 200, { login: 'eva', name: 'Eva' }));
    await page.route('**/cloud/api/collab/doc?*', (route) =>
      json(route, 200, { name: 'plan.canvas', owner: 'Matus', box: 'mattbox.local', perm: 'edit', remote: true, linked: true, me: { name: 'Eva', address: 'eva@kitchenbox.local' } }),
    );
    await routeWebSocket(page, /\/cloud\/api\/collab\/ws/, (ws) => room.connect(ws, 'eva'));
  };
  return openDiagrams(browser, origin, { routes, query: 'share=sh_1&fileId=7', first });
}

for (const [what, text] of [['torn', texts['torn.canvas']!], ['empty', '']] as const) {
  await check(`a shared file that is ${what} is not written over with the diagram on the canvas`, async () => {
    const room = yroom(text);
    const { page } = await openShared(room, 'unopened');
    await page.getByTestId('unopened').getByText('plan.canvas did not open').waitFor();
    await page.waitForTimeout(2500);
    assert.strictEqual(room.text(), text);
    await page.close();
    room.close();
  });
}

await check('a card Diagrams does not know stays in the shared file', async () => {
  const doc = obsidian() as unknown as CanvasDoc;
  const video = { id: 'v1', type: 'video', url: 'clip.webm', x: 0, y: 300, width: 200, height: 100 };
  const room = yroom(JSON.stringify({ ...doc, nodes: [...doc.nodes, video] }, null, 2));
  const { page, clean } = await openShared(room, 'diagram');
  await card(page, 'Inbox').waitFor();
  assert.strictEqual(await nodes(page).count(), 3);
  await place(page, 'tool-text', 260, 420, 'Added');
  await page.waitForTimeout(1500);
  const saved = JSON.parse(room.text()) as CanvasDoc;
  assert.deepStrictEqual(saved.nodes.find((n) => n.id === 'v1'), video);
  assert.ok(saved.nodes.some((n) => n.text === 'Added'));
  await clean();
  room.close();
});

await browser.close();
closeServer();
finish();
