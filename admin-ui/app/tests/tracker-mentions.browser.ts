/* The @ list in the input bar of LosOS Repos' issues: a pick lands where
 * the @ was, and Escape closes the list alone. */

import type { Locator, Page } from 'playwright';
import assert from './assert.ts';
import { browser, check, closeServer, finish, json, open } from './tracker-page.ts';

const shots = Bun.env.MENTION_SHOTS;

async function editor(path: string, name: string) {
  const opened = await open(path);
  const { page } = opened;
  await page.route('**/cloud/api/files/search?*', (route) =>
    json(route, 200, { entries: [{ id: 7, path: 'Plans/plan.canvas', name: 'plan.canvas', dir: false }] }),
  );
  const field = page.getByRole('textbox', { name, exact: true });
  await field.click();
  return { ...opened, field, picker: page.getByTestId('mention-picker') };
}

const newIssue = () => editor('/issues?new=1&into=bt&title=Bold', 'Description');

const eva = (picker: Locator) => picker.getByTestId('mention-option').filter({ hasText: 'Eva' });

const stored = async (field: Locator) => (await field.getAttribute('data-value'))?.trimEnd();

const type = (page: Page, text: string) => page.keyboard.type(text, { delay: 15 });

await check('a click on a person writes them, and typing goes on after them', async () => {
  const { page, field, picker, settle } = await newIssue();
  await type(page, 'Ask @ev');
  await eva(picker).click();
  await picker.waitFor({ state: 'detached' });
  if (shots !== undefined) await page.screenshot({ path: `${shots}/picked.png` });
  await type(page, 'about it');
  assert.equal(await stored(field), 'Ask @eva about it');
  await settle();
  await page.close();
});

await check('Enter picks the marked person in the middle of a line', async () => {
  const { page, field, picker, settle } = await newIssue();
  await type(page, 'First\nAsk  today');
  for (const _ of 'today ') await page.keyboard.press('ArrowLeft');
  await type(page, '@ev');
  await eva(picker).waitFor();
  await page.keyboard.press('Enter');
  await picker.waitFor({ state: 'detached' });
  assert.equal(await stored(field), 'First\nAsk @eva  today');
  await settle();
  await page.close();
});

await check('a file is written as a link', async () => {
  const { page, field, picker, settle } = await newIssue();
  await type(page, 'See @plan');
  await picker.getByTestId('mention-option').filter({ hasText: 'plan.canvas' }).click();
  await type(page, 'first');
  assert.equal(await stored(field), 'See [@plan.canvas](/diagrams?file=Plans%2Fplan.canvas) first');
  await settle();
  await page.close();
});

await check('Escape closes the list and leaves the dialog and the text', async () => {
  const { page, field, picker, settle } = await newIssue();
  await type(page, '@ev');
  await eva(picker).waitFor();
  await page.keyboard.press('Escape');
  await picker.waitFor({ state: 'detached' });
  await page.waitForTimeout(400);
  assert.equal(await picker.count(), 0, 'the list came back');
  assert.equal(await page.locator('dialog[open]').count(), 1, 'the dialog closed too');
  await type(page, 'a');
  await page.waitForTimeout(400);
  assert.equal(await picker.count(), 0, 'the list came back while the word went on');
  await type(page, ' and @ev');
  await eva(picker).click();
  assert.equal(await stored(field), '@eva and @eva');
  await settle();
  await page.close();
});

await check('a comment on an issue offers people too', async () => {
  const { page, field, picker, settle } = await editor('/issues/BT-1', 'Comment');
  await type(page, 'Thanks @');
  await eva(picker).click();
  assert.equal(await stored(field), 'Thanks @eva');
  await settle();
  await page.close();
});

await browser.close();
await closeServer();
finish();
