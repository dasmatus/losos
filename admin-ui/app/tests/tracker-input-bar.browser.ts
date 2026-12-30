/* The input bar of LosOS Chat in the issues of LosOS Repos: a comment sent
 * with Enter, files and a recording that go to the project, a comment the
 * box refused, the page's shortcuts while one types, and the same bar for a
 * new issue and a description. The API is stood in (tracker-files.ts);
 * nix/tests/repos-issues.nix writes a comment on a real box. */

import type { Locator, Page } from 'playwright';
import assert from './assert.ts';
import { pickFiles } from './harness.ts';
import { browser, check, closeServer, finish, open } from './tracker-page.ts';
import { hum, talk } from './tracker-files.ts';

const written = (field: Locator) => field.getAttribute('data-value');
/** A string in a CSS selector, where a line break is `\\a `. */
const css = (text: string): string => `"${text.replaceAll('"', '\\"').replaceAll('\n', '\\a ')}"`;
const until = (field: Locator, text: string) => field.and(field.page().locator(`[data-value=${css(text)}]`)).waitFor();

async function issue(options: Parameters<typeof open>[1] = {}) {
  const opened = await open('/issues/p/BT', options);
  const { page, m } = opened;
  const said = await talk(page, m, 'BT-1');
  await page.locator('[data-issue-list] [data-issue-key="BT-1"]').click();
  const bar = page.locator('[data-composer]');
  const field = bar.getByRole('textbox', { name: 'Comment' });
  await field.waitFor();
  return { ...opened, said, bar, field };
}

const comments = (page: Page) => page.locator('[data-comment]');

await check('the comment box has the buttons of the bar in LosOS Chat, and Enter comments', async () => {
  const { page, said, bar, field, settle } = await issue();
  for (const name of ['Attach files', 'Emoji', 'Record a voice message']) await bar.getByRole('button', { name }).waitFor();
  // s and j are shortcuts of the page, letters in the box.
  await field.click();
  await page.keyboard.type('**js** first');
  assert.equal(await page.locator('[data-menu="state"]').count(), 0, 'a letter opened a menu');
  await page.keyboard.press('Shift+Enter');
  await page.keyboard.type('second');
  await until(field, '**js** first\nsecond');
  assert.deepEqual(said.comments, []);
  await page.keyboard.press('Enter');
  await comments(page).getByText('second').waitFor();
  assert.deepEqual(said.comments, ['**js** first\nsecond']);
  assert.equal(await written(field), '');
  await settle();
  await page.close();
});

await check('a picked file goes to the project and into the words being written', async () => {
  const { page, said, bar, field, settle } = await issue();
  await field.click();
  await page.keyboard.type('See');
  await pickFiles(bar.locator('input[type=file]'), [
    { name: 'plán (1).png', bytes: 'png', type: 'image/png' },
    { name: 'log.txt', bytes: 'lines', type: 'text/plain' },
  ]);
  const files = '/repos/api/v1/tracker/files';
  await until(field, `See\n![plán (1).png](${files}/f1/pl%C3%A1n%20%281%29.png)\n[log.txt](${files}/f2/log.txt)`);
  assert.deepEqual(said.files, [
    { name: 'plán (1).png', size: 3 },
    { name: 'log.txt', size: 5 },
  ]);
  await bar.getByRole('button', { name: 'Send' }).click();
  await comments(page).getByRole('img', { name: 'plán (1).png' }).waitFor();
  assert.equal(await comments(page).getByRole('link', { name: 'log.txt' }).getAttribute('href'), `${files}/f2/log.txt`);
  await settle();
  await page.close();
});

await check('a recording is a comment with a player', async () => {
  const { page, said, bar, settle } = await issue();
  await hum(page);
  await bar.getByRole('button', { name: 'Record a voice message' }).click();
  const stop = bar.getByRole('button', { name: 'Stop and send' });
  await stop.waitFor();
  await page.waitForTimeout(900);
  await stop.click();
  await comments(page).locator('audio').waitFor();
  assert.match(said.comments[0] ?? '', /^\[Voice message\.(webm|ogg)\]\(\/repos\/api\/v1\/tracker\/files\/f1\//);
  assert.ok((said.files[0]?.size ?? 0) > 0, 'the recording was empty');
  await settle();
  await page.close();
});

await check('a comment the box refused comes back into the box', async () => {
  const { page, said, field, settle } = await issue();
  said.refuse = true;
  await field.click();
  await page.keyboard.type('Kept');
  await page.keyboard.press('Enter');
  await page.getByText('The box is busy.').first().waitFor();
  await until(field, 'Kept');
  await settle();
  await page.close();
});

await check('a new issue is written in the same bar, where Enter breaks a line', async () => {
  const { page, m, settle } = await open('/issues?new=1&into=bt&title=Bold');
  await talk(page, m, 'BT-1');
  const dialog = page.locator('[data-create-issue]');
  const field = dialog.getByRole('textbox', { name: 'Description' });
  await field.click();
  await page.keyboard.type('**May**');
  await page.keyboard.press('Enter');
  await page.keyboard.type('# Notes');
  await until(field, '**May**\n# Notes');
  await page.keyboard.type(' @ev');
  await page.getByTestId('mention-option').filter({ hasText: 'Eva' }).click();
  await until(field, '**May**\n# Notes @eva ');
  await dialog.getByRole('button', { name: 'Emoji' }).click();
  await page.getByRole('dialog').getByRole('searchbox').or(page.getByPlaceholder(/emoji/i)).first().fill('fish');
  await page.keyboard.press('Enter');
  await dialog.locator('[data-value*="🐟"]').waitFor();
  await pickFiles(dialog.locator('input[type=file]'), [{ name: 'log.txt', bytes: 'lines', type: 'text/plain' }]);
  await dialog.locator('[data-value$="/f1/log.txt)"]').waitFor();
  await field.click();
  await page.keyboard.press('Control+Enter');
  await dialog.waitFor({ state: 'hidden' });
  const post = m.calls.find((c) => c.method === 'POST' && c.path === '/tracker/issues')!;
  assert.match(post.body.body, /^\*\*May\*\*\n# Notes @eva 🐟\n\[log\.txt\]/u);
  await settle();
  await page.close();
});

await check('a description is changed in it: Ctrl+Enter saves, Escape leaves', async () => {
  const { page, m, settle } = await open('/issues/p/BT?open=BT-2');
  const shown = page.locator('[data-description]');
  await shown.hover();
  await shown.getByRole('button').click();
  const field = page.locator('[data-text-bar]').getByRole('textbox', { name: 'Description' });
  await field.waitFor();
  await page.keyboard.press('Escape');
  await shown.waitFor();
  await shown.getByRole('button').click();
  await field.waitFor();
  await page.keyboard.type(' More.');
  await page.keyboard.press('Control+Enter');
  await shown.waitFor();
  const patch = m.calls.find((c) => c.method === 'PATCH' && c.path === '/tracker/issues/BT-2')!;
  assert.match(patch.body.body, / More\.|^ More\./);
  await settle();
  await page.close();
});

await browser.close();
await closeServer();
finish();
