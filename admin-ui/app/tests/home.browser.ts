/* The Overview as a personal home (src/home/): the greeting and its
 * question, recent files, a quick message, the person's repositories with
 * pull requests open and the issues assigned to them, widgets after. The
 * real dist/ bundle under the appliance CSP, every app stubbed. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { check, finish } = runner();
const served = await serve({ csp: true });
const browser = await launch();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Person { name: string; displayName: string; groups: string[]; admin: boolean; spareKey: boolean; sections: string[]; shared: string[] }

async function open({ person }: { person: Person }) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/pins', (route) => json(route, 200, { pins: [], limit: 24 }));
  await page.route('**/api/me', (route) => json(route, 200, person));
  await routeDesk(page);
  await page.goto(served.origin + '/', { waitUntil: 'networkidle' });
  return { page, errors };
}

/* The Overview's desk, as the apps answer: two recent files, Eva to write
 * to, one repository of the person's with a pull request open (and one
 * without, left out), and two issues assigned to them on one board. */
async function routeDesk(page: Page) {
  const stamp = Math.floor(Date.now() / 1000) - 120;
  await page.route('**/cloud/api/files/recent', (route) =>
    json(route, 200, { entries: [
      { id: 7, path: 'Plans.md', name: 'Plans.md', dir: false, size: 10, mtime: stamp, etag: 'a', mime: 'text/markdown', favorite: false },
      { id: 8, path: 'Budget.sheetx', name: 'Budget.sheetx', dir: false, size: 10, mtime: stamp - 3600, etag: 'b', mime: 'application/octet-stream', favorite: false },
    ] }),
  );
  await page.route('**/api/chat/people', (route) =>
    json(route, 200, { people: [{ userId: '@matus:box', displayName: 'Matus' }, { userId: '@eva:box', displayName: 'Eva' }] }),
  );
  const repo = (name: string, id: number) => ({ id, owner: { login: 'notshared' }, name, full_name: `notshared/${name}`, empty: false, permissions: { admin: true, push: true, pull: true } });
  await page.route('**/repos/api/v1/user', (route) => json(route, 200, { id: 1, login: 'notshared' }));
  await page.route('**/repos/api/v1/user/repos', (route) => json(route, 200, [repo('losos', 1), repo('quiet', 2)]));
  await page.route('**/repos/api/v1/repos/*/*/pulls?state=open', (route) =>
    json(route, 200, route.request().url().includes('/losos/') ? [{ number: 4, title: 'Greet the owner', state: 'open', updated_at: '2026-12-15T07:00:00Z', created_at: '2026-12-15T07:00:00Z' }] : []),
  );
  const state = { id: 1, projectId: 3, name: 'In progress', category: 'started', color: '#c2410c', position: 1 };
  const issue = (n: number, title: string) => ({ id: n, projectId: 3, key: `HOME-${n}`, number: n, title, state, priority: 2, assignee: 'notshared' });
  await page.route('**/repos/api/v1/tracker', (route) =>
    json(route, 200, { me: 'notshared', projects: [{ id: 3, key: 'HOME', name: 'Home', color: '#2563eb' }], views: [], unread: 0, assigned: 2, people: [], ai: false, today: '2026-12-15' }),
  );
  await page.route('**/repos/api/v1/tracker/issues?*', (route) => json(route, 200, { issues: [issue(1, 'Fix the gate'), issue(2, 'Paint the fence')] }));
}

await check('the homepage greets the person and shows their files, a quick message, pull requests and boards', async () => {
  const { page, errors } = await open({
    desk: true,
    person: { name: 'matus', displayName: 'Matus', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], shared: ['chat'] },
  });
  await page.getByTestId('overview-greeting').getByText(/, Matus$/).waitFor();
  await page.getByTestId('overview-question').getByText('What will you do today?').waitFor();
  const files = page.locator('[data-desk="files"]');
  await files.getByRole('link', { name: /Plans\.md/ }).waitFor();
  assert.equal(await files.getByRole('link', { name: /Plans\.md/ }).getAttribute('href'), '/cloud/open/7');
  const repos = page.locator('[data-desk="repos"]');
  await repos.getByText('Greet the owner', { exact: false }).waitFor();
  assert.equal(await repos.getByText('quiet').count(), 0, 'a repository with no pull request open is listed');
  assert.equal(await repos.getByRole('link', { name: /losos/ }).getAttribute('href'), '/repos/notshared/losos/pulls');
  const boards = page.locator('[data-desk="boards"]');
  await boards.getByRole('link', { name: /Fix the gate/ }).waitFor();
  assert.equal(await boards.getByRole('link', { name: /Paint the fence/ }).getAttribute('href'), '/repos/issues/HOME-2');
  await boards.getByRole('link', { name: 'Home', exact: true }).waitFor();
  const message = page.locator('[data-desk="message"]');
  assert.deepEqual(await message.locator('option').allInnerTexts(), ['Eva'], 'the person can write to themselves');
  // Widgets come after the desk.
  const order = await page.locator('.losos-overview > *').evaluateAll((els) => els.map((e) => e.getAttribute('data-desk') ?? e.tagName.toLowerCase()));
  assert.deepEqual(order.filter((x) => x !== 'div'), ['header', 'files', 'message', 'repos', 'boards', 'section']);
  await page.route('**/chat/**', (route) => route.fulfill({ status: 200, contentType: 'text/html', body: '<title>chat</title>' }));
  await message.getByRole('textbox', { name: 'Message' }).fill('Lunch at one?');
  await message.getByRole('button', { name: 'Send' }).click();
  await page.waitForURL(/\/chat\//);
  const sent = new URL(page.url());
  assert.equal(sent.searchParams.get('with'), '@eva:box');
  assert.equal(sent.searchParams.get('text'), 'Lunch at one?');
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await served.close();
finish();
