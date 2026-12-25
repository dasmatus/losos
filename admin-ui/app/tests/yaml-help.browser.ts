/* YAML while it is written: a machine's cloud-init file on the Machines page,
 * and a workflow or a Compose file in LosOS Cloud's text editor. The answers
 * come from backend/yaml-help-core, whose own tests hold them to what the box
 * reads; this holds each editor to the answers.
 *
 *   bun tests/yaml-help.browser.ts */

import type { Locator, Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, routeWebSocket, runner, serve } from './harness.ts';
import { Box, Fixture } from './machine-images-box.ts';
import { yroom } from './yroom.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

const editor = (page: Page) => page.locator('.cm-content');
const list = (page: Page) => page.locator('.cm-tooltip-autocomplete');
const row = (page: Page, name: string): Locator =>
  list(page).locator('li').filter({ has: page.locator('.cm-completionLabel').getByText(name, { exact: true }) });
const names = (page: Page) => list(page).locator('.cm-completionLabel').allTextContents();

/** Types over everything, one key at a time, as a person does. */
async function type(page: Page, words: string): Promise<void> {
  await editor(page).focus();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Delete');
  await page.keyboard.type(words, { delay: 15 });
}

/** The Machines page with a system that takes cloud-init chosen. */
async function machine(): Promise<Page> {
  const { page } = await new Box(browser, origin).open();
  const vms = Fixture.vms([]);
  vms.catalogue.images[0]!.cloud_init = true;
  await page.route('**/api/vms', (route) => json(route, vms));
  await page.reload();
  await editor(page).waitFor();
  return page;
}

/** A file open in LosOS Cloud's text editor, live over a room. */
async function cloud(name: string, text: string) {
  const room = yroom(text);
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  page.setDefaultTimeout(10_000);
  const me = { name: 'Eva', address: 'eva@kitchen.local' };
  await routeWebSocket(page, /\/cloud\/api\/collab\/ws/, (socket) => room.connect(socket, 'eva'));
  await page.route('**/cloud/api/**', (route) => {
    const asked = new URL(route.request().url()).pathname;
    if (asked.endsWith('/me')) return json(route, { login: 'eva', name: 'Eva', email: '', used: 1, free: 9, product: 'LosOS Cloud' });
    if (asked.endsWith('/collab/doc')) return json(route, { name, owner: 'eva', box: 'kitchen.local', perm: 'edit', remote: false, me });
    return json(route, {});
  });
  await page.goto(`${origin}/cloud/edit/7`);
  await editor(page).getByText(text.split('\n')[0]!).first().waitFor();
  return { page, room };
}

console.log('admin-ui YAML help checks');

await check('a machine\'s cloud-init file offers its keys, and what a key takes once it is chosen', async () => {
  const page = await machine();
  await type(page, '#cloud-config\npack');
  await row(page, 'packages').waitFor();
  assert.notEqual((await page.locator('.cm-completionInfo').textContent())!.trim(), '');
  await type(page, '#cloud-config\npackage_up');
  await row(page, 'package_update').click();
  await row(page, 'true').click();
  await editor(page).getByText('package_update: true').waitFor();
  await page.context().close();
});

await check('Enter after a whole word breaks the line, and no letter is lost', async () => {
  const page = await machine();
  await type(page, '#cloud-config\npackage_update: tru');
  await row(page, 'true').waitFor();
  await page.keyboard.type('e');
  await page.waitForTimeout(200);
  await page.keyboard.press('Enter');
  await page.keyboard.type('hostname: a');
  assert.deepEqual(await page.locator('.cm-line').allTextContents(), ['#cloud-config', 'package_update: true', 'hostname: a']);
  await page.context().close();
});

await check('a script for a new machine is left alone', async () => {
  const page = await machine();
  await type(page, '#!/bin/sh\npack');
  await page.waitForTimeout(300);
  assert.equal(await list(page).count(), 0);
  assert.equal(await page.locator('.cm-flaw').count(), 0);
  await page.context().close();
});

await check('a list at the foot of the user data lies over the card below it', async () => {
  const page = await machine();
  await type(page, '#cloud-config\n\n\n\n\n\np');
  await list(page).waitFor();
  const last = list(page).locator('li').last();
  const box = (await last.boundingBox())!;
  const above = await page.evaluate(
    ([left, top]) => {
      let found = document.elementFromPoint(left!, top!);
      while (found?.shadowRoot) found = found.shadowRoot.elementFromPoint(left!, top!);
      return found?.closest('.cm-tooltip-autocomplete') !== null;
    },
    [box.x + 20, Math.min(box.y + box.height / 2, 1390)],
  );
  assert.ok(above, 'something covers the list');
  await page.context().close();
});

await check('a workflow in LosOS Cloud offers what a step takes, and marks a key it does not know', async () => {
  const { page, room } = await cloud('ci.yml', 'on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: make\n');
  await page.locator('.cm-lineNumbers').waitFor();
  await editor(page).getByText('make').click();
  await page.keyboard.press('End');
  await page.keyboard.type('\n');
  await page.keyboard.type('wor', { delay: 15 });
  await row(page, 'working-directory').waitFor();
  await page.keyboard.press('Escape');
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.type('on: push\nenvs: 1\njobs:', { delay: 10 });
  await page.locator('.cm-flaw').first().waitFor();
  await page.close();
  room.close();
});

await check('a Compose file in LosOS Cloud offers what a service takes', async () => {
  const { page, room } = await cloud('compose.yaml', 'services:\n  web:\n    image: nginx\n');
  await editor(page).getByText('nginx').click();
  await page.keyboard.press('End');
  await page.keyboard.type('\n');
  await page.keyboard.type('hea', { delay: 15 });
  await row(page, 'healthcheck').waitFor();
  assert.ok(!(await names(page)).includes('privileged'));
  await page.close();
  room.close();
});

await check('a file of words in LosOS Cloud stays as it was', async () => {
  const { page, room } = await cloud('letter.md', 'Dear all\n');
  assert.equal(await page.locator('.cm-lineNumbers').count(), 0);
  await editor(page).click();
  await page.keyboard.type('services', { delay: 15 });
  await page.waitForTimeout(300);
  assert.equal(await list(page).count(), 0);
  await page.close();
  room.close();
});

await browser.close();
await closeServer();
finish();
