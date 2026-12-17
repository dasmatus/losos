/* LosOS Repos's issues and boards in LosOS Office (src/repos/tracker/embed/,
 * src/cloud/office/paper/tracker-*.ts), with the tracker's API stubbed.
 *
 * What is checked: `<Issue id>` draws the issue's state, title and label
 * from the tracker, and again when it changes; one the reader may not see
 * shows its key and "Not available" and nothing of the issue; `<Board>`
 * draws the issues its props pick as columns, asking the tracker with
 * exactly that filter; Insert › Issue searches and writes `<Issue id />`;
 * Insert › Issue board writes the filters picked as `<Board … />`; the
 * presentation draws them live too; and none of it adds a policy
 * violation. */

import type { BrowserContext, Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { json, paperCloud } from './paper-cloud.ts';
import { caretAfter, roomHas } from './paper-place.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

const state = (id: number, name: string, category: string) => ({ id, projectId: 1, name, category, color: '', position: id });
const bug = { id: 1, name: 'bug', color: '#d33', description: '' };
const issue = (n: number, title: string, st: ReturnType<typeof state>, labels: (typeof bug)[], assignee: string | null) => ({
  id: n, projectId: 1, key: `LOS-${n}`, number: n, title, body: '', state: st, priority: 2, estimate: null, assignee, creator: 'matus',
  cycleId: null, parentId: null, parentKey: null, due: null, sort: n, repo: null, labels, comments: 0, children: 0, childrenClosed: 0,
  created: '2026-12-01', updated: '2026-12-01', startedAt: null, completedAt: null, canceledAt: null, url: `/repos/issues/LOS-${n}`,
});

/** The tracker as the stub answers it, and every list query it was asked. */
function tracker() {
  const doing = state(3, 'Doing', 'started');
  const issues = [
    issue(1, 'Fix the rain barrel tap', doing, [bug], 'matus'),
    issue(2, 'Plant tomatoes', state(2, 'To do', 'unstarted'), [], null),
    issue(3, 'Buy seeds', state(4, 'Done', 'done'), [bug], 'matus'),
  ];
  const asked: URLSearchParams[] = [];
  const project = { id: 1, key: 'LOS', name: 'Garden', description: '', color: '', lead: null, visibility: 'private', archived: false, created: '', updated: '', repos: [], permission: 'admin', states: [doing], labels: [bug], cycles: [] };
  const routes = async (context: BrowserContext) => {
    await context.route('**/repos/api/v1/tracker**', (route) => {
      const url = new URL(route.request().url());
      const p = url.pathname.slice('/repos/api/v1/tracker'.length);
      if (p === '') return json(route, 200, { me: 'matus', projects: [project], views: [], unread: 0, assigned: 1, people: [{ login: 'matus', fullName: 'Matus' }], ai: false, today: '2026-12-15' });
      if (p === '/issues') {
        asked.push(url.searchParams);
        const q = (url.searchParams.get('q') ?? '').toLowerCase();
        const label = url.searchParams.get('label');
        const cat = url.searchParams.get('category')?.split(',').flatMap((c) => (c === 'active' ? ['backlog', 'unstarted', 'started'] : [c]));
        const hits = issues.filter((i) => i.title.toLowerCase().includes(q) && (!label || i.labels.some((l) => l.name === label)) && (!cat || cat.includes(i.state.category)));
        return json(route, 200, { issues: hits });
      }
      const one = issues.find((i) => p === `/issues/${i.key}`);
      // SEC-1 is someone else's: the tracker says only that there is none.
      return one ? json(route, 200, { ...one, comments: [], children: [], activity: [], relations: [], links: [], subscribers: [], subscribed: false, permission: 'admin', project }) : json(route, 404, { message: 'no issue' });
    });
  };
  return { issues, asked, routes };
}

const garden = `# Garden

Next up is <Issue id="LOS-1" />, and <Issue id="SEC-1" /> is not ours.

<Board project="LOS" state="open" layout="board" />
`;

const chip = (page: Page, key: string) => page.locator(`[data-testid=paper-editor] [data-issue-chip][data-issue="${key}"]`);
const insert = async (page: Page, id: string) => {
  await page.getByTestId('paper-insert').click();
  await page.locator(`[data-insert="${id}"]`).click();
};

console.log('office embeds checks');

await check('an issue is drawn live, a hidden one says only its key, and a board shows its columns', async () => {
  const t = tracker();
  const { page, context, errors, room } = await openPaper('Garden.paper', garden, { routes: t.routes });
  const one = chip(page, 'LOS-1');
  await one.locator('text=Fix the rain barrel tap').waitFor();
  assert.ok((await one.textContent())!.includes('bug'));
  const hidden = chip(page, 'SEC-1');
  await page.locator('[data-issue-chip=hidden][data-issue="SEC-1"]').waitFor();
  assert.equal((await hidden.textContent())!.trim(), 'SEC-1Not available');
  const board = page.locator('[data-testid=paper-editor] [data-board-embed=shown]');
  await board.waitFor();
  assert.deepEqual(await board.locator('[data-column]').evaluateAll((s) => s.map((e) => e.getAttribute('data-column'))), ['unstarted', 'started']);
  const listed = t.asked.find((q) => q.get('project') === 'LOS')!;
  assert.equal(listed.get('category'), 'active');

  // The issue changes in LosOS Repos; the page shows it when it comes back.
  t.issues[0]!.title = 'Fix the tap for good';
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await one.locator('text=Fix the tap for good').waitFor();
  // Nothing of the file moved.
  assert.equal(room.text(), garden);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('Insert › Issue searches the issues and writes <Issue id />', async () => {
  const t = tracker();
  const { page, context, errors, room } = await openPaper('Garden.paper', garden, { routes: t.routes });
  await caretAfter(page, 'not ours.');
  await insert(page, 'issue');
  const picker = page.getByTestId('tracker-picker');
  await picker.getByTestId('tracker-picker-search').fill('tomat');
  await picker.locator('[data-issue-key="LOS-2"]').waitFor();
  await picker.locator('[data-issue-key="LOS-1"]').waitFor({ state: 'detached' });
  assert.equal(await picker.locator('[role=option]').count(), 1);
  await picker.locator('[role=option]').first().click();
  await roomHas(room, (x) => x.includes('not ours.<Issue id="LOS-2" />'), 'the issue was written');
  await chip(page, 'LOS-2').locator('text=Plant tomatoes').waitFor();
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('Insert › Issue board writes the filters picked as <Board … />', async () => {
  const t = tracker();
  const { page, context, errors, room } = await openPaper('Garden.paper', garden, { routes: t.routes });
  await caretAfter(page, 'not ours.');
  await insert(page, 'board');
  const picker = page.getByTestId('tracker-picker');
  await picker.locator('[data-filter=project] select, select[data-filter=project]').selectOption('LOS');
  await picker.locator('[data-filter=state] select, select[data-filter=state]').selectOption('open');
  await picker.locator('[data-filter=label] select, select[data-filter=label]').selectOption('bug');
  await picker.locator('[data-filter=layout] select, select[data-filter=layout]').selectOption('board');
  await picker.locator('[data-issue-key="LOS-3"]').waitFor({ state: 'detached' });
  await picker.locator('[data-issue-key="LOS-1"]').waitFor();
  assert.equal((await picker.getByTestId('tracker-picker-count').textContent())!.trim(), '1 issue now');
  await picker.getByTestId('tracker-picker-add').click();
  await roomHas(room, (x) => x.includes('<Board project="LOS" state="open" label="bug" layout="board" />'), 'the board was written');
  await page.locator('[data-testid=paper-editor] [data-board-embed=shown][data-count="1"]').waitFor();
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a presentation plays its issues and boards live', async () => {
  const t = tracker();
  const deck = `<Slide layout="content">\n# Status\n\n<Issue id="LOS-1" />\n\n<Board project="LOS" />\n</Slide>\n`;
  const { page, context, errors, room } = await openPaper('Status.slides', deck, { routes: t.routes });
  await page.getByTestId('paper-filmstrip').focus();
  await page.keyboard.press('f');
  const shown = page.getByTestId('paper-presenter');
  await shown.locator('[data-issue-chip=shown][data-issue="LOS-1"]').waitFor();
  await shown.locator('[data-board-embed=shown][data-count="3"]').waitFor();
  assert.equal(await shown.locator('a[href="/repos/issues/LOS-1"]').count() > 0, true);
  const violations = await page.evaluate(() => window.__violations);
  assert.deepEqual(violations, []);
  await page.keyboard.press('Escape');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await browser.close();
await closeServer();
closeRooms();
finish();
