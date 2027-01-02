/* LosOS Repos's Invited page (src/repos/invited.tsx): of all the person may
 * open, only the private repositories of others that they were added to. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureRepo } from './repos-fixtures.ts';
import { answerRepos } from './repos-walk-box.ts';

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

function repo(id: number, login: string, name: string, visibility: string, updated: string) {
  return { ...fixtureRepo(), id, owner: { login }, name, full_name: `${login}/${name}`, private: visibility === 'private', visibility, updated };
}

const own = repo(1, 'notshared', 'notes', 'private', '2026-10-21T09:00:00Z');
const everyone = [
  own,
  repo(2, 'eva', 'garden', 'private', '2026-10-19T09:00:00Z'),
  repo(3, 'eva', 'recipes', 'internal', '2026-10-20T09:00:00Z'),
  repo(4, 'jana', 'site', 'public', '2026-10-20T09:00:00Z'),
  repo(5, 'jana', 'thesis', 'private', '2026-10-20T09:00:00Z'),
];

/** LosOS Repos at `path` with `repos` to list; `me` is null for a visitor. */
async function open(path: string, repos: unknown[], me?: null): Promise<{ page: Page; done: () => Promise<void> }> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  context.setDefaultTimeout(10_000);
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await answerRepos(page, () => Promise.resolve(), me);
  if (me !== null) await page.route('**/repos/api/v1/user/repos', (route) => route.fulfill({ json: repos }));
  await page.goto(origin + path);
  return {
    page,
    done: async () => {
      assert.deepEqual(errors, []);
      await context.close();
    },
  };
}

await check('Invited lists the private repositories of others, the last changed first', async () => {
  const { page, done } = await open('/repos', everyone);
  await page.locator('[data-repos] tbody tr').nth(4).waitFor();
  const entry = page.getByRole('navigation').getByRole('link', { name: 'Invited', exact: true });
  await entry.click();
  await page.locator('[data-invited] [data-repos]').waitFor();
  assert.deepEqual(await page.locator('[data-invited] tbody a').allTextContents(), ['jana/thesis', 'eva/garden']);
  assert.equal(await entry.getAttribute('aria-current'), 'page');
  assert.equal(await page.getByRole('navigation').getByRole('link', { name: 'Repositories', exact: true }).getAttribute('aria-current'), null);
  assert.equal(await page.locator('[data-invited] tbody a').last().getAttribute('href'), '/repos/eva/garden');
  await done();
});

await check('with no invitation it says so', async () => {
  const { page, done } = await open('/repos/invited', [own]);
  await page.locator('[data-invited]').getByText('No invitations yet').waitFor();
  await done();
});

await check('a visitor is told to sign in', async () => {
  const { page, done } = await open('/repos/invited', [], null);
  await page.locator('[data-invited]').getByText('Sign in to see the repositories you are invited to.').waitFor();
  await done();
});

await browser.close();
await close();
finish();
