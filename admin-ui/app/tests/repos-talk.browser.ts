/* Writing on a pull request in LosOS Repos, under the admin page's policy:
 * its title, base and description, comments changed and deleted, drafts,
 * merging by itself, labels and assignees, the names in its text as links,
 * and the form that opens one. TalkBox stands in for the box. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { shot, type Start, TalkBox } from './repos-talk-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

type Setup = { locale?: string; dark?: boolean; box?: Start };

async function open(path: string, { locale = 'en-US', dark = false, box: start }: Setup = {}) {
  const box = new TalkBox(start);
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, locale, colorScheme: dark ? 'dark' : 'light' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), 'a'.repeat(64));
  await box.stand(page);
  await page.goto(`${origin}/repos/notshared/notes${path}`);
  await page.waitForLoadState('networkidle');
  const done = async () => {
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
    await page.close();
  };
  return { page, box, done };
}

const comment = (page: Page, text: string) => page.locator('[data-comment]', { hasText: text });

await check('the title, the base and the description are changed in place', async () => {
  const { page, box, done } = await open('/pulls/3');
  await page.getByRole('button', { name: 'Edit the title and the base branch' }).click();
  const form = page.locator('[data-title-form]');
  await form.getByLabel('Title').fill('Plant in April');
  await form.getByLabel('Branch to merge into').selectOption('winter');
  assert.equal(await form.locator('option', { hasText: 'plant-earlier' }).count(), 0, 'not into itself');
  await shot(page, 'edit-title');
  await form.getByRole('button', { name: 'Save' }).click();
  await page.locator('[data-pull-title]', { hasText: 'Plant in April' }).waitFor();
  assert.deepEqual(box.written().at(-1)?.body, { title: 'Plant in April', base: 'winter' });
  await page.locator('[data-words-menu]').first().click();
  await page.getByRole('menuitem', { name: 'Edit' }).click();
  await page.getByRole('textbox', { name: 'Description' }).fill('Shorter.');
  await page.getByRole('button', { name: 'Save' }).click();
  await comment(page, 'Shorter.').waitFor();
  assert.deepEqual(box.written().at(-1)?.body, { body: 'Shorter.' });
  await done();
});

await check('a comment of one\'s own is changed, with when in a tooltip; an administrator deletes any', async () => {
  const { page, box, done } = await open('/pulls/3');
  await comment(page, 'warm enowgh').locator('[data-words-menu]').click();
  await page.getByRole('menuitem', { name: 'Edit' }).click();
  await page.getByRole('textbox', { name: 'Comment' }).first().fill('It is warm enough.');
  await shot(page, 'edit-comment');
  await page.getByRole('button', { name: 'Save' }).click();
  await comment(page, 'warm enough.').locator('[data-edited]', { hasText: 'edited' }).hover();
  await page.locator('[data-slot="hint-popup"]', { hasText: '2026' }).waitFor();
  await comment(page, 'NOT-2').locator('[data-words-menu]').click();
  assert.equal(await page.getByRole('menuitem', { name: 'Edit' }).count(), 0, 'nobody changes the words of another');
  await page.getByRole('menuitem', { name: 'Delete' }).click();
  await shot(page, 'delete-comment');
  await page.getByRole('dialog', { name: 'Delete this comment?' }).getByRole('button', { name: 'Delete' }).click();
  await comment(page, 'NOT-2').waitFor({ state: 'detached' });
  assert.deepEqual(box.written().at(-1), { method: 'DELETE', path: '/issues/comments/21', body: null });
  await done();
});

await check('without rights there is no menu on the words of others', async () => {
  const { page, done } = await open('/pulls/3', { box: { permission: 'read' } });
  await comment(page, 'warm enowgh').locator('[data-words-menu]').waitFor();
  assert.equal(await page.locator('[data-words-menu]').count(), 1);
  assert.equal(await page.getByRole('button', { name: 'Add labels' }).count(), 0);
  assert.equal(await page.getByRole('button', { name: 'Edit the title and the base branch' }).count(), 0);
  await done();
});

await check('a line comment is changed and deleted', async () => {
  const { page, box, done } = await open('/pulls/3/files');
  const mine = page.locator('[data-line-comment="12"]');
  await mine.locator('[data-words-menu]').click();
  await page.getByRole('menuitem', { name: 'Edit' }).click();
  await mine.getByRole('textbox').fill('They get it in May.');
  await mine.getByRole('button', { name: 'Save' }).click();
  await mine.locator('[data-edited]').waitFor();
  assert.equal(box.written().at(-1)?.method, 'PUT');
  await shot(page, 'line-comment');
  await mine.locator('[data-words-menu]').click();
  await page.getByRole('menuitem', { name: 'Delete' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
  await mine.waitFor({ state: 'detached' });
  await done();
});

await check('an open pull request turns into a draft and back', async () => {
  const { page, box, done } = await open('/pulls/3');
  await page.getByRole('button', { name: 'Turn back into a draft' }).click();
  await page.locator('[data-draft]', { hasText: 'This is a draft' }).waitFor();
  assert.equal(await page.locator('[data-merge]').count(), 0, 'a draft cannot be merged');
  await page.locator('[data-pull-page]').getByText('Draft', { exact: true }).waitFor();
  await shot(page, 'draft');
  await page.getByRole('button', { name: 'Ready for review' }).click();
  await page.locator('[data-merge]').waitFor();
  assert.deepEqual(box.written().map((c) => c.body), [{ draft: true }, { draft: false }]);
  await done();
});

await check('the box merges when ready, says by whom, and is told not to', async () => {
  const { page, box, done } = await open('/pulls/3');
  await page.locator('[data-auto-merge="off"]').click();
  await page.locator('[data-menu="auto-merge"]').waitFor();
  await shot(page, 'auto-merge-menu');
  await page.getByRole('menuitemcheckbox').click();
  await page.locator('[data-style="squash"]').click();
  const on = page.locator('[data-auto-merge="on"]');
  await on.getByText('set this to merge when it is ready').hover();
  await page.locator('[data-slot="hint-popup"]', { hasText: 'Not every check has passed yet.' }).waitFor();
  await shot(page, 'auto-merge-on');
  assert.deepEqual(box.written().at(-1)?.body, { style: 'squash', head_commit_id: 'b'.repeat(40), delete_branch: false });
  await on.getByRole('button', { name: 'Turn off' }).click();
  await page.locator('[data-auto-merge="off"]').waitFor();
  assert.equal(box.written().at(-1)?.method, 'DELETE');
  await done();
});

await check('nothing to wait for, nothing to turn on', async () => {
  const { page, done } = await open('/pulls/3', { box: { check: 'success' } });
  await page.locator('[data-merge]').waitFor();
  assert.equal(await page.locator('[data-auto-merge]').count(), 0);
  await done();
});

await check('labels and assignees are changed beside the conversation, and the issues it closes listed', async () => {
  const { page, box, done } = await open('/pulls/3');
  await page.getByRole('button', { name: 'Add labels' }).click();
  await page.locator('[data-menu="labels"] [data-label="docs"]').click();
  await page.locator('[data-side="labels"]', { hasText: 'docs' }).waitFor();
  await shot(page, 'labels');
  assert.deepEqual(box.written().at(-1)?.body, { labels: ['garden', 'docs'] });
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Assign people' }).click();
  await page.locator('[data-menu="assignees"] [data-login="notshared"]').click();
  await page.locator('[data-side="assignees"] li').nth(1).waitFor();
  assert.deepEqual(box.written().at(-1)?.body, { assignees: ['eva', 'notshared'] });
  assert.equal(await page.locator('[data-side="closes"] a', { hasText: 'NOT-4' }).getAttribute('href'), '/repos/issues/NOT-4');
  await done();
});

await check('numbers and names in the words are links, but not in code', async () => {
  const { page, done } = await open('/pulls/3');
  const links = await page.locator('[data-comment] [data-issue-ref]').evaluateAll((all) => all.map((a) => [a.textContent, a.getAttribute('href')]));
  assert.deepEqual(links, [
    ['#4', '/repos/notshared/notes/issues/4'],
    ['other/garden#6', '/repos/other/garden/issues/6'],
    ['#7', '/repos/notshared/notes/issues/7'],
    ['NOT-2', '/repos/issues/NOT-2'],
  ]);
  await shot(page, 'conversation');
  await page.locator('[data-issue-ref]', { hasText: '#7' }).click();
  await page.waitForURL('**/notes/pulls/7');
  await done();
});

await check('a new one starts from the template and the oldest commit, and what is typed stays', async () => {
  const { page, box, done } = await open('/compare?head=plant-earlier');
  const form = page.locator('[data-new-pull]');
  assert.equal(await form.getByLabel('Title').inputValue(), 'Plant the tomatoes in April');
  assert.equal(await form.getByLabel('Description').inputValue(), '## What\n\n## How it was tried\n');
  await shot(page, 'new-pull-request');
  await form.getByLabel('Description').fill('My own words');
  await page.getByLabel('Branch to merge into').selectOption('winter');
  await page.waitForURL('**base=winter**');
  assert.equal(await form.getByLabel('Description').inputValue(), 'My own words');
  await form.getByRole('button', { name: 'Open as draft' }).click();
  await page.waitForURL('**/pulls/3');
  assert.deepEqual(box.written().at(-1)?.body, { title: 'Plant the tomatoes in April', body: 'My own words', head: 'plant-earlier', base: 'winter', draft: true });
  await page.locator('[data-draft]').waitFor();
  await done();
});

await check('in the dark, and in German', async () => {
  const dark = await open('/pulls/3', { dark: true, box: { auto: { user: { login: 'eva' }, style: 'merge', delete_branch: true, since: '2026-10-21T09:00:00Z', waits_for: 'changes' } } });
  await dark.page.locator('[data-auto-merge="on"]', { hasText: 'Eva' }).waitFor();
  await shot(dark.page, 'conversation-dark');
  await dark.done();
  const german = await open('/pulls/3', { locale: 'de-DE', box: { draft: true } });
  await german.page.getByRole('button', { name: 'Bereit zum Review' }).waitFor();
  await shot(german.page, 'draft-de');
  await german.done();
});

await browser.close();
await closeServer();
finish();
