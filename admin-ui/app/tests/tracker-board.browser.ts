/* A board with no repository behind it, made from the sidebar's New board,
 * from All issues and from the empty My issues page of a box with no
 * project yet. The board opens with the new issue ready to fill in.
 * TRACKER_SHOTS=<dir> keeps a picture of each step. */

import assert from './assert.ts';
import { browser, check, closeServer, finish, open, origin } from './tracker-page.ts';

declare global {
  interface Window {
    __texts: string[];
  }
}

type Opened = Awaited<ReturnType<typeof open>>;

/** Fills in the board's form and waits for the new issue on its board. */
async function makeBoard({ page }: Opened) {
  const form = page.locator('[data-new-board]');
  await form.waitFor();
  await form.getByLabel('Name').fill('Garden');
  await page.evaluate(() => {
    window.__texts = [];
    new MutationObserver(() => window.__texts.push(document.body.innerText)).observe(document.body, { subtree: true, childList: true });
  });
  await form.getByRole('button', { name: 'Make the board' }).click();
  const issue = page.locator('[data-create-issue]');
  await issue.waitFor();
  assert.equal(await issue.getByLabel('Project').inputValue(), 'BT');
  await page.waitForURL(/\/repos\/issues\/p\/BT\?layout=board$/);
  const texts = await page.evaluate(() => window.__texts);
  assert.ok(!texts.some((text) => text.includes('There is no such project')), 'the new board was called missing on the way');
  return issue;
}

const shots = (page: { screenshot: (o: { path: string }) => Promise<unknown> }) => (name: string) =>
  Bun.env.TRACKER_SHOTS ? page.screenshot({ path: `${Bun.env.TRACKER_SHOTS}/${name}.png` }) : undefined;

await check("the sidebar's New board makes a board with no repository and opens it", async () => {
  const opened = await open('/issues', { viewport: { width: 1600, height: 900 } });
  const { page, m, settle } = opened;
  const shot = shots(page);
  await page.locator('[data-issue-list]').waitFor();
  await shot('sidebar');
  await page.getByRole('link', { name: 'New board' }).click();
  const form = page.locator('[data-new-board]');
  await form.waitFor();
  await page.locator('[data-prefer-repo]').getByRole('link', { name: 'Pick a repository' }).waitFor();
  await page.waitForTimeout(500);
  await shot('new-board');
  const issue = await makeBoard(opened);
  await issue.getByRole('button', { name: 'Cancel' }).click();
  await issue.waitFor({ state: 'detached' });
  await page.locator('[data-card][data-issue-key="BT-3"]').waitFor();
  const post = m.calls.find((c) => c.method === 'POST' && c.path === '/tracker/projects')!;
  assert.equal(post.body.name, 'Garden');
  assert.equal(post.body.repo, undefined);
  await settle();
  await page.close();
});

await check('My issues on a box with no project offers New board', async () => {
  const opened = await open('/issues', { viewport: { width: 1600, height: 900 }, empty: true });
  const { page, m, settle } = opened;
  const shot = shots(page);
  const empty = page.locator('[data-issues-empty="no-projects"]');
  await empty.waitFor();
  await page.waitForTimeout(500);
  await shot('no-projects');
  await empty.getByRole('link', { name: 'New board' }).click();
  await makeBoard(opened);
  assert.ok(m.calls.some((c) => c.method === 'POST' && c.path === '/tracker/projects'));
  await settle();
  await page.close();
});

await check('All issues with no board shows New board in place of New issue, and the first issue follows', async () => {
  const opened = await open('/issues/all', { empty: true });
  const { page, m, settle } = opened;
  const scope = page.locator('[data-tracker-scope="all"]');
  await scope.locator('[data-new-board-link]').first().waitFor();
  assert.equal(await scope.locator('[data-new-issue]').count(), 0);
  await scope.locator('[data-new-board-link]').first().click();
  const issue = await makeBoard(opened);
  await issue.locator('[data-create-title]').fill('Order the seeds');
  await issue.getByRole('button', { name: 'Make the issue' }).click();
  await page.waitForURL(/open=BT-\d+/);
  const post = m.calls.find((c) => c.method === 'POST' && c.path === '/tracker/issues')!;
  assert.equal(post.body.project, 'BT');
  assert.equal(post.body.title, 'Order the seeds');
  await page.reload();
  await page.locator('[data-tracker-scope="project"]').waitFor();
  assert.equal(await page.locator('[data-create-issue]').count(), 0);
  await settle();
  await page.close();
});

await check('C on All issues with no board starts at the board', async () => {
  const opened = await open('/issues/all', { empty: true });
  await opened.page.locator('[data-issues-empty="no-projects"]').waitFor();
  await opened.page.keyboard.press('c');
  await makeBoard(opened);
  await opened.settle();
  await opened.page.close();
});

await check('All issues with a board offers New board and New issue, a project only New issue', async () => {
  const { page, settle } = await open('/issues/all');
  const all = page.locator('[data-tracker-scope="all"]');
  await all.locator('[data-new-issue]').waitFor();
  assert.equal(await all.locator('[data-new-board-link]').count(), 1);
  await page.goto(`${origin}/repos/issues/p/BT`);
  const project = page.locator('[data-tracker-scope="project"]');
  await project.locator('[data-new-issue]').waitFor();
  assert.equal(await project.locator('[data-new-board-link]').count(), 0);
  await settle();
  await page.close();
});

await browser.close();
await closeServer();
finish();
