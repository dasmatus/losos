/* The hints in changed code (src/repos/hints/) in a browser: the switch, a
 * server the box has to fetch first, the frame it runs in, and what a
 * person reads when there is none. The server is a stand-in for
 * rust-analyzer; nix/tests/language-servers.nix runs the real one. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, stash } from './harness.ts';
import { FilesPages, type FilesPage } from './repos-files-page.ts';
import { fixtureChange, fixtureFiles } from './repos-files-fixtures.ts';
import { fixtureHead } from './repos-fixtures.ts';
import { packed } from './tarred.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const pages = new FilesPages(browser, origin);
const bed = 'garden/core/src/bed.rs';

/* It names what it can reach: nothing, in the frame's own origin. */
const standIn = `let wasm_bindgen = (() => {
  const code = new Map();
  const shut = () => {
    try {
      const request = new XMLHttpRequest();
      request.open('GET', '${origin}/index.html', false);
      request.send();
      return 'open:';
    } catch {
      return 'shut:';
    }
  };
  class Repository {
    put(path, text) { code.set(path, text); }
    open() { if (!code.has('/std/core/src/lib.rs')) throw new Error('no library'); }
    hints(path) {
      const line = code.get(path).split('\\n').findIndex((text) => text.includes('&& !self.storm')) + 1;
      return JSON.stringify([[line, 8, 'since:'], [line, 21, self.origin + ':'], [line, 24, shut()]]);
    }
  }
  return { initSync() {}, Repository };
})();`;
const server = await stash('server.tgz', packed({ 'package/server.js': standIn, 'package/server_bg.wasm': '', 'package/std/core/src/lib.rs': '' }));
const code = await stash('code.tgz', packed({ [bed]: `${'\n'.repeat(33)}        since > self.every && !self.storm\n` }));

interface Box {
  /** What index.json says of the server, one after the other. */
  states: object[];
  sources?: number;
  installs: number;
  asked: string[];
}

async function answer(page: Page, box: Box): Promise<void> {
  await page.route('**/language-servers/kept/index.json', (route) => {
    const now = box.states.length > 1 ? box.states.shift() : box.states[0];
    return route.fulfill({ json: { servers: [{ name: 'rust-analyzer', ...now }] } });
  });
  await page.route('**/language-servers/kept/*.tgz', (route) => route.fulfill({ path: server }));
  await page.route('**/api/mason/servers/rust-analyzer/install', (route) => {
    box.installs += 1;
    return route.fulfill({ status: 202, json: { state: 'running' } });
  });
  await page.route('**/repos/api/v1/repos/notshared/notes/sources/**', (route) => {
    box.asked.push(new URL(route.request().url()).pathname.split('/sources/')[1] ?? '');
    return box.sources === undefined ? route.fulfill({ path: code }) : route.fulfill({ status: box.sources, json: { message: 'no' } });
  });
}

const done = { state: 'done', file: 'rust-analyzer-1.tgz' };
const rustAlone = () => fixtureFiles().filter(({ filename }) => !filename.endsWith('.ts'));
const boxWith = (states: object[]): Box => ({ states, installs: 0, asked: [] });
const flip = (on: FilesPage) => on.page.getByRole('switch', { name: 'Show hints' });
const line = (on: FilesPage) => on.file(bed).locator('tr').filter({ hasText: '&& !' }).first();

await check('the box fetches the server, which runs with no origin and no network, and its names are in the new lines', async () => {
  const on = await pages.open({ files: rustAlone() });
  const box = boxWith([{ state: 'failed', file: null }, { state: 'running', file: null }, done]);
  await answer(on.page, box);
  assert.equal(await on.page.locator('[data-hint]').count(), 0, 'off until it is asked for');
  assert.deepEqual(box.asked, []);
  await flip(on).focus();
  await on.page.keyboard.press('Space');
  await on.page.getByText('Reading the code.').waitFor();
  await line(on).locator('[data-hint]').first().waitFor();
  assert.deepEqual(await on.page.locator('[data-hint]').allTextContents(), ['since:', 'null:', 'shut:']);
  await on.page.locator('[data-hints="on"]').waitFor();
  assert.deepEqual([box.installs, box.asked], [1, [`${fixtureHead()}/rust`]]);
  await on.shot('hints-unified');

  // The file's own text is what a person copies.
  const copied = await line(on).locator('td').last().evaluate((cell) => {
    getSelection()?.selectAllChildren(cell);
    return getSelection()?.toString();
  });
  assert.equal(copied?.trim(), 'since > self.every && !self.storm');
  await on.page.getByRole('radio', { name: 'Split' }).click();
  assert.equal(await on.file(bed).locator('td[data-side="new"] [data-hint]').count(), 3);
  assert.equal(await on.file(bed).locator('td[data-side="old"] [data-hint]').count(), 0);

  // Kept in the browser, and gone with its server once it is off.
  await on.page.reload();
  await line(on).locator('[data-hint]').first().waitFor();
  assert.equal(await on.page.locator('iframe[src^="/language-servers/"]').count(), 1);
  await flip(on).focus();
  await on.page.keyboard.press('Space');
  await on.page.waitForFunction(() => document.querySelector('[data-hint], iframe[src^="/language-servers/"]') === null);
  await on.close();
});

await check('a person reads why there are none', async () => {
  for (const [states, sources, words] of [
    [[{ state: 'failed', file: null }], undefined, 'The box could not get the language server for this code.'],
    [[done], 413, 'This repository has too much code for a browser to read.'],
    [[done], 404, 'The code of this commit could not be loaded.'],
  ] as const) {
    const on = await pages.open({ files: rustAlone() });
    await answer(on.page, { ...boxWith([...states]), sources });
    await flip(on).focus();
    await on.page.keyboard.press('Space');
    await on.page.locator('[data-hints]').getByText(words).waitFor();
    await on.close();
  }
});

await check('it fits a phone, and a pull request with no such code has no switch', async () => {
  const phone = await pages.open({ width: 390, dark: true });
  await flip(phone).waitFor({ state: 'attached' });
  await phone.shot('hints-phone');
  await phone.close();
  const none = await pages.open({ files: [fixtureChange({ filename: 'a.md', patch: '@@ -1 +1 @@\n-a\n+b' })] });
  assert.equal(await flip(none).count(), 0);
  await none.close();
});

await browser.close();
await closeServer();
finish();
