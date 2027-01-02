/* LosOS Diagrams edited together, in a LosOS Cloud file's room
 * (tests/yroom.ts in place of backend/src/cloud/collab/room.rs): two people
 * see each other's pointer as their profile picture in their colour, their
 * picks outlined, their changes merged, undo each one's own; a slow tab and
 * a quick one settle on one text without fighting; a view-only share from
 * another box takes no change. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { type CanvasDoc, card, json, obsidian, openDiagrams, place } from './diagrams-page.ts';
import { launch, routeWebSocket, runner, serve, stash } from './harness.ts';
import { yroom } from './yroom.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

/* A 2×2 PNG, red: enough to be a picture the page may draw. */
function picture(): Uint8Array {
  return Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEklEQVR4nGP4z8DAwMDAwMAAAA0AAf9Q2+8AAAAASUVORK5CYII='), (c) => c.charCodeAt(0));
}

/** Matus and Eva with the same file open, both in `room`. */
async function together(room: ReturnType<typeof yroom>) {
  const person = (name: string, login: string, accent: string) => async (page: Page) => {
    await page.route('**/cloud/api/me', (route) => json(route, 200, { login, name }));
    await page.route('**/cloud/api/files/content?*', (route) => route.fulfill({ status: 200, contentType: 'application/json', headers: { ETag: '"v1"' }, body: room.text() }));
    await page.route('**/cloud/api/files?*', (route) => json(route, 200, { folder: { path: 'Diagrams' }, entries: [{ id: 7, path: 'Diagrams/plan.canvas', name: 'plan.canvas', dir: false, size: 1, mtime: 0, etag: 'v1' }] }));
    await page.route('**/cloud/api/collab/doc?*', (route) =>
      json(route, 200, { name: 'plan.canvas', owner: 'matus', box: 'mattbox.local', perm: 'edit', remote: false, me: { name, address: `${login}@mattbox.local` } }),
    );
    await page.route(/\/api\/profiles\/(matus|eva)$/, (route) => {
      const who = route.request().url().endsWith('eva') ? 'eva' : 'matus';
      return json(route, 200, { login: who, accent: who === login ? accent : 'teal', picture: `/api/profiles/${who}/picture` });
    });
    const face = await stash('face.png', picture());
    await page.route('**/api/profiles/*/picture', (route) => route.fulfill({ status: 200, contentType: 'image/png', path: face }));
    await routeWebSocket(page, /\/cloud\/api\/collab\/ws/, (ws) => room.connect(ws, login));
  };
  const query = 'file=' + encodeURIComponent('Diagrams/plan.canvas');
  const a = await openDiagrams(browser, origin, { routes: person('Matus', 'matus', 'teal'), query });
  const b = await openDiagrams(browser, origin, { routes: person('Eva', 'eva', 'violet'), query });
  for (const { page } of [a, b]) {
    await card(page, 'Inbox').waitFor();
    const group = page.locator('[data-testid=live-people] [data-faces]');
    await group.locator('[data-face]').nth(1).waitFor();
    // A picture inside a button must not sit off the group's line.
    const off = await group.evaluate((element) =>
      [...element.querySelectorAll('[data-slot=avatar]')].map((face) => Math.round(face.getBoundingClientRect().y - element.getBoundingClientRect().y)));
    assert.deepEqual(off, [0, 0]);
  }
  return { a, b };
}

await check('edited together: pointers are profile pictures, changes merge, undo is each one\'s own', async () => {
  const room = yroom(JSON.stringify(obsidian(), null, 2));
  const { a, b } = await together(room);
  await place(a.page, 'tool-text', 80, 450, 'From Matus');
  await card(b.page, 'From Matus').waitFor();

  // Eva picks Inbox and moves her pointer: Matus sees her picture there.
  await card(b.page, 'Inbox').click();
  const box = (await b.page.getByTestId('diagram-wrap').boundingBox())!;
  await b.page.mouse.move(box.x + 420, box.y + 380, { steps: 3 });
  const eva = a.page.locator('[data-testid=peers] [data-peer="eva@mattbox.local"]');
  await eva.locator('[data-peer-picture]').waitFor();
  await eva.locator('.dg-peer-sel').waitFor();
  assert.strictEqual(await eva.getAttribute('data-accent'), 'violet', 'her own colour from her profile');
  assert.strictEqual(await eva.locator('[data-peer-picture]').getAttribute('href'), '/api/profiles/eva/picture');
  await eva.getByText('Eva').waitFor();

  // Both change the file at once: Eva's messages wait until both are down.
  room.hold('eva');
  await place(a.page, 'tool-text', 230, 450, 'Card A');
  await place(b.page, 'tool-text', 420, 450, 'Card B');
  room.release('eva');
  for (const { page } of [a, b]) for (const w of ['Card A', 'Card B']) await card(page, w).waitFor();
  await a.page.waitForTimeout(1200);
  const doc = JSON.parse(room.text()) as CanvasDoc;
  for (const w of ['From Matus', 'Card A', 'Card B']) assert.ok(doc.nodes.some((n) => n.text === w), w);
  assert.strictEqual(new Set(doc.nodes.map((n) => n.id)).size, doc.nodes.length);
  assert.strictEqual(doc['x-plugin-doc'].version, 2, 'a key this page does not know stays');

  // Undo takes back Matus's last card, not Eva's.
  await a.page.getByTestId('undo').click();
  await card(b.page, 'Card A').waitFor({ state: 'detached' });
  assert.strictEqual(await card(a.page, 'Card B').count(), 1);
  for (const { clean } of [a, b]) await clean();
  room.close();
});

await check('a slow tab and a quick one settle on one text and then stay quiet', async () => {
  const room = yroom(JSON.stringify(obsidian(), null, 2));
  const { a, b } = await together(room);
  const cdp = await b.page.context().newCDPSession(b.page);
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 8 });
  for (let i = 0; i < 3; i++) {
    room.hold('eva');
    await place(a.page, 'tool-text', 80 + 130 * i, 220, `A${i}`);
    await place(b.page, 'tool-text', 80 + 130 * i, 340, `B${i}`);
    room.release('eva');
  }
  const words = [0, 1, 2].flatMap((i) => [`A${i}`, `B${i}`]);
  for (const { page } of [a, b]) for (const w of words) await card(page, w).waitFor();
  await a.page.waitForTimeout(3000);
  let updates = 0;
  const count = () => updates++;
  room.doc.on('update', count);
  await a.page.waitForTimeout(4000);
  room.doc.off('update', count);
  assert.strictEqual(updates, 0, 'no rewrite after the two settled');
  const doc = JSON.parse(room.text()) as CanvasDoc;
  for (const w of words) assert.strictEqual(doc.nodes.filter((n) => n.text === w).length, 1, w);
  assert.strictEqual(new Set(doc.nodes.map((n) => n.id)).size, doc.nodes.length);
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 1 });
  for (const { clean } of [a, b]) await clean();
  room.close();
});

await check('a view-only diagram shared from another box takes no change', async () => {
  const room = yroom(JSON.stringify(obsidian(), null, 2));
  const before = room.text();
  const routes = async (page: Page) => {
    await page.route('**/cloud/api/me', (route) => json(route, 200, { login: 'eva', name: 'Eva' }));
    await page.route('**/cloud/api/collab/doc?*', (route) =>
      json(route, 200, { name: 'plan.canvas', owner: 'Matus', box: 'mattbox.local', perm: 'read', remote: true, linked: true, me: { name: 'Eva', address: 'eva@kitchenbox.local' } }),
    );
    await routeWebSocket(page, /\/cloud\/api\/collab\/ws\?.*share=sh_1/, (ws) => room.connect(ws, 'eva'));
  };
  const { page, clean } = await openDiagrams(browser, origin, { routes, query: 'share=sh_1&fileId=7' });
  await card(page, 'Inbox').waitFor();
  await page.getByTestId('live-people').getByText('View only').waitFor();
  await place(page, 'tool-text', 260, 420);
  await page.getByText('You can view this diagram but not change it.', { exact: true }).first().waitFor();
  assert.strictEqual(room.text(), before, 'the room kept its text');
  await clean();
  room.close();
});

await browser.close();
closeServer();
finish();
