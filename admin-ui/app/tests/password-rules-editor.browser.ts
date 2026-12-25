/* The editor of the box's own password rules: what it offers while an
 * administrator types, what it says of a word, a call and a mistake. The
 * answers come from backend/password-rules-core, whose own tests hold them
 * to the language; this holds the editor to the answers.
 *
 *   bun tests/password-rules-editor.browser.ts */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { opener } from './password-rules-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const open = opener(browser, origin);
const script = 'let ours = ["losos"];\n\nrule "No word of ours" {\n    !password.has(ours)\n}\n';

const section = (page: Page) => page.getByTestId('users-password-rules');
const editor = (page: Page) => section(page).locator('.cm-content');
const list = (page: Page) => section(page).locator('.cm-tooltip-autocomplete');
const text = async (page: Page) => (await editor(page).locator('.cm-line').allTextContents()).join('\n');

/** The names on the list, once `first` is the chosen one. */
async function offered(page: Page, first: string): Promise<string[]> {
  await list(page).locator('li[aria-selected] .cm-completionLabel').getByText(first, { exact: true }).waitFor();
  return list(page).locator('.cm-completionLabel').allTextContents();
}

/** Types over everything, one key at a time, as a person does. */
async function type(page: Page, words: string): Promise<void> {
  await editor(page).click();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Delete');
  await page.keyboard.type(words, { delay: 15 });
}

/** CodeMirror ignores a key that comes right after the list opens, and
 *  Escape first ends a search for words. */
const settle = (page: Page) => page.waitForTimeout(120);

console.log('admin-ui password rules editor checks');

await check('a rule is written from suggestions alone', async () => {
  const { page, context } = await open({ script });
  await type(page, 'ru');
  await offered(page, 'rule');
  await settle(page);
  await page.keyboard.press('Enter');
  await page.keyboard.type('Long');
  await page.keyboard.press('Tab');
  await page.keyboard.type('pass');
  await offered(page, 'password');
  await settle(page);
  await page.keyboard.press('Tab');
  await page.keyboard.type('.');
  const methods = await offered(page, 'has');
  assert.ok(!methods.includes('push'), 'a password is offered what a list can do');
  assert.deepEqual(methods.slice(0, 4), ['has', 'times', 'matches', 'find_all']);
  await page.keyboard.type('len');
  await offered(page, 'len');
  await settle(page);
  await page.keyboard.press('Enter');
  await page.keyboard.type(' >= 16');
  assert.equal(await text(page), 'rule "Long" {\n    password.len() >= 16\n}');
  await section(page).locator('li', { hasText: 'Long' }).waitFor();
  assert.equal(await page.getByTestId('password-rules-flaw').count(), 0);
  await context.close();
});

await check('a suggestion has its icon, how it is written and what it means', async () => {
  const { page, context } = await open({ script });
  await type(page, 'password.ha');
  await offered(page, 'has');
  const chosen = list(page).locator('li[aria-selected]');
  assert.equal(await chosen.locator('svg').getAttribute('data-sort'), 'method');
  assert.equal(await chosen.locator('.cm-completionDetail').textContent(), '(word: string | int | array) -> bool');
  await section(page).locator('.cm-completionInfo').getByText('Whether it contains the word').waitFor();
  await context.close();
});

await check('the script’s own names are offered, and nothing inside a text', async () => {
  const { page, context } = await open({ script });
  await type(page, 'let ours = ["a"]; ou');
  await offered(page, 'ours');
  await page.keyboard.press('Escape');
  await list(page).waitFor({ state: 'detached' });
  await type(page, 'let ours = "pass');
  await settle(page);
  assert.equal(await list(page).count(), 0, 'words are offered inside a text');
  await page.keyboard.press('Control+Space');
  await settle(page);
  assert.equal(await list(page).count(), 0, 'words are offered inside a text when asked for');
  await context.close();
});

await check('a call shows what it takes until the cursor leaves it', async () => {
  const { page, context } = await open({ script });
  const hint = section(page).locator('.cm-describe b');
  await type(page, 'password.sub_string(');
  await hint.getByText('start: int').waitFor();
  await page.keyboard.type('0, ');
  await hint.getByText('length: int').waitFor();
  await settle(page);
  await page.keyboard.press('Escape');
  await hint.waitFor({ state: 'detached' });
  await page.keyboard.type('4');
  await hint.waitFor();
  await page.keyboard.press('End');
  await hint.waitFor({ state: 'detached' });
  await context.close();
});

await check('a word says what it is under the pointer, and a mistake is underlined', async () => {
  const { page, context } = await open({ script });
  await editor(page).getByText('password').hover();
  await section(page).locator('.cm-describe').getByText('The password being checked.').waitFor();
  await editor(page).fill('rule "Long" {\n    password.lenght() > 2\n}');
  const flaw = editor(page).locator('.cm-flaw');
  await flaw.getByText('lenght', { exact: true }).waitFor();
  await flaw.hover();
  await section(page).locator('.cm-describe').getByText('there is no lenght').waitFor();
  await editor(page).fill('rule "Long" {\n    password.len() > 2\n}');
  await flaw.waitFor({ state: 'detached' });
  await context.close();
});

await check('on a phone the suggestions stay on the screen', async () => {
  const { page, context } = await open({ script, viewport: { width: 390, height: 844 } });
  await type(page, 'password.ha');
  await offered(page, 'has');
  const box = await list(page).boundingBox();
  assert.ok(box !== null && box.x >= 0 && box.x + box.width <= 390, `the list is at ${JSON.stringify(box)}`);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.equal(wide, 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
