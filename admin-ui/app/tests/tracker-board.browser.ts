/* A board with no repository behind it, made from the sidebar's New board
 * and from the empty My issues page of a box with no project yet.
 * TRACKER_SHOTS=<dir> keeps a picture of each step. */

import assert from './assert.ts';
import { browser, check, closeServer, finish, open } from './tracker-page.ts';

const shots = (page: { screenshot: (o: { path: string }) => Promise<unknown> }) => (name: string) =>
  Bun.env.TRACKER_SHOTS ? page.screenshot({ path: `${Bun.env.TRACKER_SHOTS}/${name}.png` }) : undefined;

await check("the sidebar's New board makes a board with no repository and opens it", async () => {
  const { page, m, settle } = await open('/issues', { viewport: { width: 1600, height: 900 } });
  const shot = shots(page);
  await page.locator('[data-issue-list]').waitFor();
  await shot('sidebar');
  await page.getByRole('link', { name: 'New board' }).click();
  const form = page.locator('[data-new-board]');
  await form.waitFor();
  await page.locator('[data-prefer-repo]').getByRole('link', { name: 'Pick a repository' }).waitFor();
  await page.waitForTimeout(500);
  await shot('new-board');
  await form.getByLabel('Name').fill('Garden');
  await form.getByRole('button', { name: 'Make the board' }).click();
  await page.locator('[data-card][data-issue-key="BT-3"]').waitFor();
  assert.match(page.url(), /\/repos\/issues\/p\/BT\?layout=board$/);
  const post = m.calls.find((c) => c.method === 'POST' && c.path === '/tracker/projects')!;
  assert.equal(post.body.name, 'Garden');
  assert.equal(post.body.repo, undefined);
  await settle();
  await page.close();
});

await check('My issues on a box with no project offers New board', async () => {
  const { page, m, settle } = await open('/issues', { viewport: { width: 1600, height: 900 }, empty: true });
  const shot = shots(page);
  const empty = page.locator('[data-issues-empty="no-projects"]');
  await empty.waitFor();
  await page.waitForTimeout(500);
  await shot('no-projects');
  await empty.getByRole('link', { name: 'New board' }).click();
  const form = page.locator('[data-new-board]');
  await form.waitFor();
  await form.getByLabel('Name').fill('Garden');
  await form.getByRole('button', { name: 'Make the board' }).click();
  await page.waitForURL(/\/repos\/issues\/p\/BT\?layout=board$/);
  assert.ok(m.calls.some((c) => c.method === 'POST' && c.path === '/tracker/projects'));
  await settle();
  await page.close();
});

await browser.close();
await closeServer();
finish();
