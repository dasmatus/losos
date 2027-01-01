/* Moving through LosOS Repos on a slow box: the page a person is on stays
 * until the next one can be drawn, a page they have seen is drawn at once,
 * and everything a page needs is asked for together. LosOS Repos answers a
 * third of a second late (repos-walk-box.ts), and every frame is looked at
 * (waiting-watch.ts). A visitor's walk is the same. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { answerRepos, type ReposBox } from './repos-walk-box.ts';
import { waitsSoFar, watchWaits } from './waiting-watch.ts';

enum Late {
  Ms = 300,
}

const { check, finish } = runner();
const { origin, close } = await serve({ csp: true });
const browser = await launch();

interface Opened {
  page: Page;
  box: ReposBox;
  done: () => Promise<void>;
}

async function open(path: string, late: (path: string) => Promise<unknown> = () => Bun.sleep(Late.Ms), me?: null): Promise<Opened> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  context.setDefaultTimeout(10_000);
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  const box = await answerRepos(page, late, me);
  await watchWaits(page);
  await page.goto(origin + path);
  return {
    page,
    box,
    done: async () => {
      assert.deepEqual(errors, []);
      await context.close();
    },
  };
}

/** A click, and what the page it opens shows. */
type Step = [name: string, click: (page: Page) => Promise<void>, shows: string];

const link = (name: string | RegExp, within = 'main'): Step[1] => (page) =>
  page.locator(within).getByRole('link', { name, exact: true }).first().click();
const tab = (name: string): Step[1] => link(name, '[data-testid=git-repo-nav]');

const reading: Step[] = [
  ['the code', link(/^(notshared\/)?notes$/), '[data-readme] strong'],
  ['a folder', link('beds'), '[data-tree] >> text=north.txt'],
  ['the code again', tab('Code'), '[data-readme] strong'],
  ['a file', link('README.md'), '[data-file] strong'],
  ['the pull requests', tab('Pull requests'), '[data-pulls]'],
  ['a pull request', link('Plant earlier'), '[data-comment] em'],
  ['its commits', link(/^Commits/, '[data-pull-page]'), '[data-pull-page] [data-commits]'],
  ['its changes', link(/^Files changed/, '[data-pull-page]'), '[data-file-diff]'],
  ['the commits', tab('Commits'), '[data-commits]'],
  ['a commit', link('Plant earlier'), '[data-commit] ~ [data-diff] [data-file-diff]'],
  ['the branches', tab('Branches'), '[data-branches]'],
];

const working: Step[] = [
  ...reading,
  ['a comparison', (page) => page.getByRole('button', { name: 'Compare' }).click(), '[data-new-pull]'],
  ['the worktrees', tab('Worktrees'), '[data-worktrees]'],
  ['the settings', tab('Settings'), '[data-repo-settings]'],
  ['the issues', tab('Issues'), '[data-issue-list] [data-issue-key="BT-1"]'],
  ['an issue', (page) => page.locator('[data-issue-list] [data-issue-key="BT-1"]').click(), '[data-reader="BT-1"]'],
  ['another issue', (page) => page.locator('[data-issue-list] [data-issue-key="BT-3"]').click(), '[data-reader="BT-3"]'],
  ['the backlog', (page) => page.getByRole('button', { name: 'Backlog' }).first().click(), '[data-tracker-scope=project]'],
  ['the inbox', link('Inbox', 'nav'), '[data-inbox-item]'],
  ['the invitations', link('Invited', 'nav'), '[data-invited]'],
  ['the list', link('Repositories', 'nav'), '[data-repos]'],
];

async function walk({ page }: Opened, steps: readonly Step[]): Promise<void> {
  for (const [name, click, shows] of steps) {
    await click(page);
    await page.locator(shows).first().waitFor();
    assert.deepEqual(await waitsSoFar(page), [], `${name} made the person wait`);
  }
}

await check('no page of LosOS Repos shows a placeholder or an empty page, the first time or the second', async () => {
  const opened = await open('/repos');
  await opened.page.locator('[data-repos]').waitFor();
  await waitsSoFar(opened.page);
  await walk(opened, [...working, ...working]);
  await opened.done();
});

await check('a visitor walks the public repositories the same way', async () => {
  const opened = await open('/repos', undefined, null);
  await opened.page.locator('[data-repos]').waitFor();
  await opened.page.locator('[data-sign-in]').waitFor();
  await waitsSoFar(opened.page);
  await walk(opened, reading);
  await opened.page.goto(`${origin}/repos/issues`);
  await opened.page.locator('main').getByText('Sign in to see the issues').waitFor();
  await opened.done();
});

await check('opening LosOS Repos leaves the sidebar as it is, and the page before until it is ready', async () => {
  const { page, done } = await open('/');
  await page.locator('main').getByText('Plans.md').waitFor();
  await waitsSoFar(page);
  const entry = page.getByRole('navigation').getByRole('link', { name: 'Repos', exact: true }).first();
  const kept = await entry.elementHandle();
  await entry.evaluate((element: HTMLElement) => element.click());
  assert.ok(await page.locator('main').getByText('Plans.md').isVisible());
  await page.locator('[data-repos]').waitFor();
  assert.deepEqual(await waitsSoFar(page), []);
  assert.ok(await kept!.evaluate((element) => element.isConnected), 'the sidebar was drawn anew');
  await done();
});

/* What each address asks for before the box has said anything. */
const together: [string, string[]][] = [
  ['/repos', ['/user', '/user/repos']],
  ['/repos/invited', ['/user', '/user/repos']],
  ['/repos/notshared/notes', ['/user', ...['', '/branches', '/contents', '/readme'].map((part) => `/repos/notshared/notes${part}`)]],
  ['/repos/notshared/notes/pulls/3', ['/repos/notshared/notes', '/repos/notshared/notes/issues/3/comments', '/repos/notshared/notes/pulls/3', '/repos/notshared/notes/pulls/3/reviews']],
  ['/repos/issues/p/BT?open=BT-1', ['/tracker', '/tracker/issues', '/tracker/issues/BT-1']],
  ['/repos/issues/BT-1', ['/tracker', '/tracker/issues', '/tracker/issues/BT-1']],
];

await check('what a page needs is asked for together', async () => {
  for (const [path, wanted] of together) {
    const answered = Promise.withResolvers<void>();
    const opened = await open('/', () => answered.promise);
    await opened.page.locator('main').getByText('Plans.md').waitFor();
    opened.box.asked();
    await opened.page.goto(origin + path);
    for (const [at, end] = [opened.box.asked(), Date.now() + 5000]; ; await Bun.sleep(50)) {
      at.push(...opened.box.asked());
      const missing = wanted.filter((question) => !at.includes(question));
      if (missing.length === 0) break;
      assert.ok(Date.now() < end, `${path} waits to ask ${missing.join(', ')}`);
    }
    answered.resolve();
    await opened.done();
  }
});

await check('a page seen before is drawn while the box says nothing', async () => {
  const { page, box, done } = await open('/repos');
  await link(/^(notshared\/)?notes$/)(page);
  await page.locator('[data-readme] strong').waitFor();
  await tab('Branches')(page);
  await page.locator('[data-branches]').waitFor();
  box.silence();
  await tab('Code')(page);
  await page.locator('[data-readme] strong').waitFor({ timeout: 1000 });
  await done();
});

await check('a repository that is not there says so, and so does a file', async () => {
  const { page, done } = await open('/repos/notshared/gone');
  await page.locator('main').getByText('There is nothing at this address.').first().waitFor();
  await page.goto(`${origin}/repos/notshared/notes/blob/gone.md`);
  await page.locator('main').getByText('There is nothing at this address.').first().waitFor();
  await page.getByTestId('git-repo-nav').getByRole('link', { name: 'Settings' }).waitFor();
  await done();
});

await browser.close();
await close();
finish();
