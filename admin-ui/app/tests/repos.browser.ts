/* LosOS Repos's pages (/repos/, a screen of the main SPA, inside its shell) under the
 * admin page's policy, with LosOS Repos's API at /repos/api/v1/ stood in by
 * page.route the way backend/src/forge/ answers. Every page fails on a CSP
 * violation or an uncaught error. Walked: the repositories, the code with
 * its README, a pull request's conversation (reviewers with the AI
 * reviewer's progress, checks, the merge box), a line comment added to a
 * review that asks for changes, a reply and a resolve, a squash merge, the
 * AI review switch in the settings, the worktrees, a comment whose Markdown
 * carries script, German, the phone layout, the repository's room in
 * LosOS Chat, and someone of another box signing in with their chat
 * address. nix/tests/repos-pages.nix and nix/tests/repos-federation.nix run the
 * same pages against real boxes. */

import { type Page, type Request, type Route } from 'playwright';

declare global {
  interface Window {
    __violations: string[];
    __owned?: unknown;
  }
}

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureBase, fixtureEva, fixtureHead, fixtureListed, fixtureMe, fixturePatch, fixtureRepo, fixtureReviewers, fixtureRoom } from './repos-fixtures.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* A call the page made: `body` is the JSON or partial body the page sent. */
interface Call {
  method: string;
  path: string;
  body: any;
}

function model() {
  return {
    pull: {
      number: 3,
      title: 'Plant earlier',
      body: 'Moves the tomatoes a month earlier.\n\n<script>window.__owned = 1</script> [bad](javascript:alert(1))',
      user: { login: 'eva' },
      state: 'open',
      created_at: '2026-10-21T08:00:00Z',
      updated_at: '2026-10-21T08:30:00Z',
      closed_at: null,
      html_url: '/repos/notshared/notes/pulls/3',
      pull_request: { head: 'plant-earlier', base: 'main', merged: false, merge_commit_sha: null },
      merged: false,
      merged_by: null as { login: string } | null,
      merged_at: null as string | null,
      merge_commit_sha: null as string | null,
      head: { ref: 'plant-earlier', sha: fixtureHead() },
      base: { ref: 'main', sha: fixtureBase() },
      merge_base: fixtureBase(),
      ahead_by: 1,
      behind_by: 0,
      mergeable: true,
      conflicts: [] as string[],
      fast_forward: true,
      reviewers: fixtureReviewers(),
      worktree: { id: 1, owner: { login: 'eva' }, computer: 'laptop', name: 'garden', head: fixtureHead(), updated_at: '2026-10-21T08:30:00Z' },
      comments: 0,
      review_comments: 1,
      can_merge: true,
      permission: 'admin',
    },
    lines: [
      {
        id: 11,
        review_id: 5,
        in_reply_to: null,
        user: { login: 'eva' },
        path: 'README.md',
        line: 3,
        side: 'new',
        commit_id: fixtureHead(),
        body: 'Beans need warmer soil, so May is right.',
        resolved: false,
        resolved_by: null as { login: string } | null,
        created_at: '2026-10-21T08:31:00Z',
      },
    ],
    reviews: [
      { id: 5, user: { login: 'eva' }, state: 'commented', body: '', commit_id: fixtureHead(), submitted_at: '2026-10-21T08:31:00Z' },
    ],
    repo: { ...fixtureRepo(), chat_room: null as string | null },
    calls: [] as Call[],
  };
}

/* `me` is who LosOS Repos says is signed in: an account, null for a visitor
 * (401), or a function of the request. */
async function open(path: string, {
  locale = 'en-US',
  viewport = { width: 1280, height: 900 },
  me = fixtureMe(),
  room = null as string | null,
}: {
  locale?: string;
  viewport?: { width: number; height: number };
  me?: ReturnType<typeof fixtureMe> | null | ((req: Request) => ReturnType<typeof fixtureMe> | null);
  room?: string | null;
} = {}): Promise<{ page: Page; m: ReturnType<typeof model>; settle: () => Promise<void> }> {
  const m = model();
  m.repo.chat_room = room;
  const page = await browser.newPage({ viewport, locale });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(e.violatedDirective));
  });
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), 'a'.repeat(64));
  // Catch-all first: last-registered matching route wins, so LosOS Repos's API below still answers.
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/health', (route) => json(route, 200, { ok: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, {
      name: 'matus',
      displayName: 'Matus',
      groups: ['losos-admins'],
      admin: true,
      spareKey: false,
      sections: ['storage', 'apps'],
      shared: [],
    }),
  );
  await page.route('**/api/settings', (route) =>
    json(route, 200, {
      sharingMyStorage: false,
      hostName: 'mattbox',
      gpuEnable: false,
      proxyEnable: false,
      clusterEnable: false,
      shareCompute: false,
      computeWindowStart: '23:00',
      computeWindowEnd: '07:00',
      hardeningMalloc: false,
      hardeningNosmt: false,
      hardeningUsbguard: false,
    }),
  );
  await page.route('**/api/profiles', (route) =>
    json(route, 200, {
      people: [
        { name: 'eva', displayName: 'Eva', pronouns: '', about: '', accent: 'rose', accentChosen: true, picture: null, banner: null },
        { name: 'matus', displayName: 'Matus', pronouns: '', about: '', accent: 'teal', accentChosen: true, picture: null, banner: null },
      ],
    }),
  );
  await page.route('**/api/chat', (route) => json(route, 200, { available: true }));
  await page.route('**/api/chat/git-room', (route) => {
    const body = route.request().postDataJSON();
    m.calls.push({ method: 'POST', path: '/api/chat/git-room', body });
    m.repo.chat_room = fixtureRoom();
    return json(route, 200, { room: fixtureRoom() });
  });
  const api = '/repos/api/v1';
  await page.route(`**${api}/**`, (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname.slice(api.length);
    const method = req.method();
    if (method !== 'GET') m.calls.push({ method, path: p, body: req.postDataJSON?.() ?? null });
    const r = '/repos/notshared/notes';
    if (p === '/user') {
      const who = typeof me === 'function' ? me(req) : me;
      return who === null ? json(route, 401, { message: 'Sign in first.' }) : json(route, 200, who);
    }
    if (p === '/matrix/session' && method === 'POST') return json(route, 200, { token: 'chat-tok', login: fixtureEva().login });
    if (p === '/user/repos') return json(route, 200, [fixtureRepo(), { ...fixtureRepo(), id: 8, name: 'site', private: false, visibility: 'public', description: '' }]);
    if (p === r && method === 'PATCH') {
      Object.assign(m.repo, req.postDataJSON());
      if (m.repo.chat_room === '') m.repo.chat_room = null;
      return json(route, 200, m.repo);
    }
    if (p === r) return json(route, 200, m.repo);
    if (p === `${r}/collaborators`) return json(route, 200, [{ id: 2, login: 'eva', full_name: 'Eva', email: '', is_admin: false, is_bot: false, permission: 'write' }]);
    if (p === `${r}/ai-review` && method === 'PUT')
      return json(route, 200, { enabled: req.postDataJSON().enabled, available: true, model: 'qwen2.5-coder:1.5b', reviewer: { login: 'losos-reviewer', full_name: 'LosOS Reviewer' }, canChange: true });
    if (p === `${r}/ai-review`) return json(route, 200, { enabled: true, available: true, model: 'qwen2.5-coder:1.5b', reviewer: { login: 'losos-reviewer', full_name: 'LosOS Reviewer' }, canChange: true });
    if (p === `${r}/branches`)
      return json(route, 200, [
        { name: 'main', default: true, commit: { sha: fixtureBase(), subject: 'First notes', date: '2026-10-20T10:00:00Z', author: 'Matus' } },
        { name: 'plant-earlier', default: false, commit: { sha: fixtureHead(), subject: 'Plant earlier', date: '2026-10-21T08:00:00Z', author: 'Eva' } },
      ]);
    if (p === `${r}/contents`)
      return json(route, 200, {
        type: 'dir',
        path: '',
        commit: fixtureBase(),
        entries: [
          { name: 'README.md', path: 'README.md', type: 'file', sha: 'c'.repeat(40), size: 52 },
          { name: 'beds', path: 'beds', type: 'dir', sha: 'd'.repeat(40), size: 0 },
        ],
      });
    if (p === `${r}/readme`)
      return json(route, 200, {
        type: 'file', name: 'README.md', path: 'README.md', sha: 'c'.repeat(40), commit: fixtureBase(), size: 52, binary: false, truncated: false,
        text: '# Notes\n\nTomatoes in **May**.\n\n- water\n- weed\n',
      });
    if (p === `${r}/pulls` && method === 'GET') return json(route, 200, [fixtureListed(m.pull)]);
    if (p === `${r}/pulls/3` && method === 'GET') return json(route, 200, m.pull);
    if (p === `${r}/pulls/3/commits`)
      return json(route, 200, [{ sha: fixtureHead(), author: { name: 'Eva', email: 'eva@box' }, date: '2026-10-21T08:00:00Z', subject: 'Plant earlier', body: '' }]);
    if (p === `${r}/pulls/3/files`)
      return json(route, 200, [
        { filename: 'README.md', previous_filename: null, status: 'modified', additions: 2, deletions: 1, binary: false, patch: fixturePatch(), too_large: false },
      ]);
    if (p === `${r}/issues/3/comments` && method === 'GET') return json(route, 200, []);
    if (p === `${r}/pulls/3/reviews` && method === 'GET') return json(route, 200, m.reviews);
    if (p === `${r}/pulls/3/reviews` && method === 'POST') {
      const body = req.postDataJSON();
      m.reviews.push({ id: 6, user: { login: 'notshared' }, state: body.event === 'REQUEST_CHANGES' ? 'changes_requested' : 'commented', body: body.body, commit_id: fixtureHead(), submitted_at: '2026-10-21T09:10:00Z' });
      return json(route, 200, m.reviews.at(-1));
    }
    if (p === `${r}/pulls/3/comments` && method === 'GET') return json(route, 200, m.lines);
    if (p === `${r}/pulls/3/comments` && method === 'POST') {
      const body = req.postDataJSON();
      const reply = { ...m.lines[0]!, id: 12, in_reply_to: body.in_reply_to, user: { login: 'notshared' }, body: body.body };
      m.lines.push(reply);
      return json(route, 200, reply);
    }
    if (p === `${r}/pulls/comments/11` && method === 'PATCH') {
      m.lines[0]!.resolved = req.postDataJSON().resolved;
      m.lines[0]!.resolved_by = { login: 'notshared' };
      return json(route, 200, m.lines[0]);
    }
    if (p === `${r}/pulls/3/ai-review`) return json(route, 200, { state: 'reviewing', filesDone: 1, filesTotal: 2, ahead: 0 });
    if (p === `${r}/commits/${fixtureHead()}/statuses`)
      return json(route, 200, {
        state: 'pending',
        statuses: [
          { context: 'mesh-ci/test', state: 'success', description: 'Passed on 2 boxes', targetUrl: null, creator: 'ci', created: '', updated: '' },
          { context: 'LosOS Reviewer', state: 'pending', description: 'Reading the changes', targetUrl: '/repos/notshared/notes/pulls/3/files', creator: 'losos-reviewer', created: '', updated: '' },
        ],
      });
    if (p === `${r}/pulls/3/merge` && method === 'POST') {
      m.pull = { ...m.pull, merged: true, state: 'closed', merged_by: { login: 'notshared' }, merged_at: '2026-10-21T09:20:00Z', merge_commit_sha: 'e'.repeat(40) };
      return json(route, 200, { merged: true, sha: 'e'.repeat(40) });
    }
    if (p === `${r}/worktrees`)
      return json(route, 200, [
        { id: 1, owner: { login: 'eva' }, computer: 'laptop', name: 'garden', branch: 'plant-earlier', head: fixtureHead(), branch_exists: true, behind_branch: false, updated_at: '2026-10-21T08:30:00Z' },
        { id: 2, owner: { login: 'notshared' }, computer: 'desk', name: 'old-try', branch: 'gone', head: fixtureBase(), branch_exists: false, behind_branch: false, updated_at: '2026-10-19T08:30:00Z' },
      ]);
    return json(route, 404, { message: `no stand-in for ${method} ${p}` });
  });
  await page.goto(`${origin}/repos${path}`);
  await page.waitForLoadState('networkidle');
  /* The toast stacks' own <style> at load is refused and harmless (their
   * stylesheet is in the bundle; see tests/mail.browser.ts). Nothing
   * after that may add a violation. */
  const atLoad = await page.evaluate(() => window.__violations);
  assert.deepEqual(atLoad, [], `CSP violations at load: ${JSON.stringify(atLoad)}`);
  const settle = async () => {
    const violations = (await page.evaluate(() => window.__violations)).slice(atLoad.length);
    assert.deepEqual(violations, [], `CSP violations: ${violations.join(', ')}`);
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
  };
  return { page, m, settle };
}

await check('the repositories are listed', async () => {
  const { page, settle } = await open('/');
  await page.getByRole('link', { name: 'notes' }).waitFor();
  await page.getByText('Notes from the garden').waitFor();
  await settle();
  await page.close();
});

await check('the code shows the folder and the README as Markdown', async () => {
  const { page, settle } = await open('/notshared/notes');
  await page.getByRole('link', { name: 'README.md' }).waitFor();
  await page.locator('[data-readme] h2', { hasText: 'Notes' }).waitFor();
  assert.equal(await page.locator('[data-readme] strong').textContent(), 'May');
  await page.getByText('https://mattbox.local/repos/notshared/notes.git').waitFor();
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/code.png`, fullPage: true });
  await settle();
  await page.close();
});

await check('the pull request list links its titles, with the branches in a tooltip', async () => {
  const { page, settle } = await open('/notshared/notes/pulls');
  const title = page.locator('[data-pulls]').getByRole('link', { name: 'Plant earlier' });
  await title.waitFor();
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/pulls.png`, fullPage: false });
  assert.equal(await page.locator('[data-pulls] .text-muted').count(), 0, 'no gray text in the list');
  await title.hover();
  await page.locator('[data-slot="hint-popup"]', { hasText: 'main ← plant-earlier' }).waitFor();
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/pulls-tooltip.png`, fullPage: false });
  await settle();
  await page.close();
});

await check('a pull request: reviewers, the AI reviewer at work, checks, worktree, merge box', async () => {
  const { page, settle } = await open('/notshared/notes/pulls/3');
  await page.locator('[data-pull-title]', { hasText: 'Plant earlier' }).waitFor();
  await page.locator('[data-reviewer="losos-reviewer"]').getByText('Bot').waitFor();
  await page.locator('[data-reviewer="jana"] [data-code-owner]', { hasText: 'Code owner' }).waitFor();
  assert.equal(await page.locator('[data-code-owner]').count(), 1, 'only Jana owns the files');
  await page.locator('[data-bot-status="reviewing"]', { hasText: '1 of 2 files' }).waitFor();
  await page.locator('[data-checks]').getByText('mesh-ci/test').waitFor();
  await page.locator('[data-worktree-badge]', { hasText: 'garden on laptop' }).waitFor();
  await page.locator('[data-merge-box="open"]').getByText('Checks are running').waitFor();
  const main = page.locator('[data-pull-page]');
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/pull.png`, fullPage: true });
  assert.equal(await main.locator('.text-muted:not(.sr-only):not(svg)').count(), 0, 'no gray text on the pull request');
  await page.locator('[data-pull-title]').hover();
  await page.locator('[data-slot="hint-popup"]', { hasText: 'wants to merge' }).waitFor();
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/pull-tooltip.png`, fullPage: false });
  // The description's script and javascript: link stay inert/safe.
  assert.equal(await page.evaluate(() => window.__owned), undefined);
  assert.equal(await page.locator('[data-comment] a', { hasText: 'bad' }).count(), 0);
  assert.equal(await page.locator('[data-comment] script').count(), 0);
  await settle();
  await page.close();
});

await check('a line comment goes into a review that asks for changes', async () => {
  const { page, m, settle } = await open('/notshared/notes/pulls/3/files');
  await page.locator('[data-file-diff="README.md"]').waitFor();
  // The removed line takes a comment on the old side.
  const removed = page.locator('tr[data-row="del"]').first();
  await removed.hover();
  await removed.locator('[data-comment-line]').click();
  await page.locator('[data-composer] textarea').fill('Why a month earlier?');
  await page.getByRole('button', { name: 'Add to review' }).click();
  await page.locator('[data-pending]').waitFor();
  await page.locator('[data-review-panel]').getByText('1 comment waiting').waitFor();
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/files.png`, fullPage: true });
  await page.locator('[data-review-panel] [role=radio], [data-review-panel] button', { hasText: 'Request changes' }).first().click();
  await page.locator('[data-submit-review]').click();
  await page.getByText('Review sent', { exact: true }).first().waitFor();
  const sent = m.calls.find((c) => c.path.endsWith('/pulls/3/reviews'))!;
  assert.equal(sent.body.event, 'REQUEST_CHANGES');
  assert.equal(sent.body.commit_id, fixtureHead());
  assert.deepEqual(sent.body.comments, [{ path: 'README.md', side: 'old', line: 2, body: 'Why a month earlier?' }]);
  await settle();
  await page.close();
});

await check('a thread takes a reply and is resolved', async () => {
  const { page, m, settle } = await open('/notshared/notes/pulls/3/files');
  const thread = page.locator('[data-thread="11"]');
  await thread.getByText('Beans need warmer soil').waitFor();
  await thread.getByRole('button', { name: 'Reply' }).click();
  await thread.locator('textarea').fill('Fair, keeping May for beans.');
  await thread.getByRole('button', { name: 'Reply' }).click();
  await thread.getByText('Fair, keeping May for beans.').waitFor();
  await thread.getByRole('button', { name: 'Resolve' }).click();
  await page.locator('[data-thread="11"]', { hasText: 'Resolved by notshared' }).waitFor();
  assert.ok(m.calls.some((c) => c.method === 'PATCH' && c.body.resolved === true));
  await settle();
  await page.close();
});

await check('a squash merge sends the head it showed', async () => {
  const { page, m, settle } = await open('/notshared/notes/pulls/3');
  await page.locator('[data-merge-box="open"]').waitFor();
  await page.locator('[data-merge-box] button', { hasText: 'Squash' }).click();
  await page.locator('[data-merge]').click();
  await page.locator('[data-merge-box="merged"]').waitFor();
  const merge = m.calls.find((c) => c.path.endsWith('/merge'))!;
  assert.equal(merge.body.style, 'squash');
  assert.equal(merge.body.head_commit_id, fixtureHead());
  assert.equal(merge.body.delete_branch, true);
  await settle();
  await page.close();
});

await check('the worktrees and how to mark one', async () => {
  const { page, settle } = await open('/notshared/notes/worktrees');
  await page.locator('[data-worktree="garden"]').getByRole('link', { name: '#3' }).waitFor();
  await page.locator('[data-worktree="old-try"]').getByText('Branch deleted').waitFor();
  await page.locator('[data-worktree-howto]').getByText('push.pushOption "worktree=fix-backup"', { exact: false }).waitFor();
  await settle();
  await page.close();
});

await check('the AI review switch in the settings turns LosOS Reviewer off', async () => {
  const { page, m, settle } = await open('/notshared/notes/settings');
  const box = page.locator('[data-ai-review-setting="on"]');
  await box.getByText('qwen2.5-coder:1.5b on this box comments on every pull request', { exact: false }).waitFor();
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/settings.png`, fullPage: true });
  await box.getByRole('switch').click({ force: true });
  await page.locator('[data-ai-review-setting="off"]').waitFor();
  await page.getByText('AI review is off', { exact: true }).first().waitFor();
  const put = m.calls.find((c) => c.method === 'PUT' && c.path.endsWith('/ai-review'))!;
  assert.deepEqual(put.body, { enabled: false });
  await settle();
  await page.close();
});

await check("the room switch makes the repository's room in LosOS Chat and the header links it", async () => {
  const { page, m, settle } = await open('/notshared/notes/settings');
  const off = page.locator('[data-chat-room-setting="off"]');
  await off.getByText('Talk about this repository in LosOS Chat').waitFor();
  await off.getByText('People join when you invite them from chat', { exact: false }).waitFor();
  await off.getByRole('switch').click({ force: true });
  const on = page.locator('[data-chat-room-setting="on"]');
  await on.waitFor();
  await page.getByText('The room is ready', { exact: true }).first().waitFor();
  const made = m.calls.find((c) => c.path === '/api/chat/git-room')!;
  assert.deepEqual(made.body, { owner: 'notshared', repo: 'notes' });
  const link = `/chat/?join=${encodeURIComponent(fixtureRoom())}&via=mattbox.local`;
  assert.equal(await on.locator('[data-chat-room-open]').getAttribute('href'), link);
  await page.getByRole('link', { name: 'Code' }).first().click();
  await page.locator('[data-readme]').waitFor();
  assert.equal(await page.locator('[data-chat-room]').getAttribute('href'), link);
  await page.getByRole('link', { name: 'Settings' }).first().click();
  await on.getByRole('switch').click({ force: true });
  await page.locator('[data-chat-room-setting="off"]').waitFor();
  const unlinked = m.calls.find((c) => c.method === 'PATCH')!;
  assert.deepEqual(unlinked.body, { chat_room: '' });
  await settle();
  await page.close();
});

await check('a visitor goes to their own box to say who they are', async () => {
  const { page, settle } = await open('/notshared/notes', { me: null });
  await page.locator('[data-readme]').waitFor();
  await page.locator('[data-chat-sign-in]').click();
  await page.locator('[data-chat-address]').fill('eva');
  await page.locator('[data-chat-continue]').click();
  await page.getByText('A chat address looks like @you:yourbox.local.').waitFor();
  await page.locator('[data-chat-address]').fill('@eva:kitchenbox.local');
  await settle();
  await page.route('https://kitchenbox.local/**', (route) =>
    route.fulfill({ status: 200, contentType: 'text/html', body: '<p>kitchenbox</p>' }),
  );
  await page.locator('[data-chat-continue]').click();
  await page.waitForURL('https://kitchenbox.local/chat/vouch**');
  const asked = new URL(page.url()).searchParams;
  assert.equal(asked.get('for'), new URL(origin).host);
  assert.equal(asked.get('back'), `${origin}/repos/notshared/notes`);
  await page.close();
});

await check('back from their box, someone of another box keeps to their own branches', async () => {
  const { page, m, settle } = await open('/notshared/notes#chat-token=openid-tok&chat-server=kitchenbox.local&chat-name=Eva', {
    me: (req: Request) => (req.headers().authorization === 'token chat-tok' ? fixtureEva() : null),
    room: fixtureRoom(),
  });
  await page.locator('[data-testid="signed-in-name"]', { hasText: 'Eva' }).waitFor();
  const session = m.calls.find((c) => c.path === '/matrix/session')!;
  assert.deepEqual(session.body, { access_token: 'openid-tok', matrix_server_name: 'kitchenbox.local', display_name: 'Eva' });
  assert.equal(new URL(page.url()).hash, '');
  assert.equal(await page.evaluate(() => localStorage.getItem('losos-repos-chat-token')), 'chat-tok');
  await page.locator('[data-contributor-note]').getByText('eva@kitchenbox.local/', { exact: false }).waitFor();
  assert.equal(
    await page.locator('[data-chat-room]').getAttribute('href'),
    `https://kitchenbox.local/chat/?join=${encodeURIComponent(fixtureRoom())}&via=mattbox.local`,
  );
  assert.equal(await page.locator('[data-chat-sign-in]').count(), 0);
  await settle();
  await page.close();
});

await check('German says du', async () => {
  const { page, settle } = await open('/notshared/notes/pulls/3/files', { locale: 'de-DE' });
  await page.locator('[data-review-panel]').getByText('Dein Review').waitFor();
  await settle();
  await page.close();
});

await check('a phone gets no sideways scroll on the pull request', async () => {
  const { page, settle } = await open('/notshared/notes/pulls/3', { viewport: { width: 390, height: 844 } });
  await page.locator('[data-pull-title]').waitFor();
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.ok(wide <= 0, `the page scrolls sideways by ${wide}px`);
  await settle();
  await page.close();
});

await check('Repos lives in the main sidebar; the repository keeps in-page tabs, not a second top bar', async () => {
  const { page, settle } = await open('/notshared/notes');
  const sections = page.getByRole('navigation', { name: 'Sections', exact: true });
  await sections.getByRole('link', { name: 'Repos', exact: true }).waitFor();
  await sections.getByRole('link', { name: 'Repositories' }).waitFor();
  await sections.getByRole('link', { name: 'Issues', exact: true }).waitFor();
  assert.equal(await page.locator('header').filter({ hasText: 'LosOS Repos' }).count(), 0);
  await page.getByTestId('git-repo-nav').getByRole('link', { name: 'Code' }).waitFor();
  await page.getByTestId('git-repo-nav').getByRole('link', { name: 'Pull requests' }).waitFor();
  await settle();
  await page.close();
});

await check('on a repository only Repositories is the filled current item, not Repos as well', async () => {
  const { page, settle } = await open('/notshared/notes');
  const sections = page.getByRole('navigation', { name: 'Sections', exact: true });
  const git = sections.getByRole('link', { name: 'Repos', exact: true });
  const repos = sections.getByRole('link', { name: 'Repositories' });
  await repos.waitFor();
  assert.equal(await git.getAttribute('aria-current'), null, 'Git parent is not the current page');
  assert.equal(await repos.getAttribute('aria-current'), 'page', 'Repositories marks the repository');
  assert.notEqual(await git.getAttribute('data-active'), 'true', 'Git parent is not a filled pill');
  assert.equal(await repos.getAttribute('data-active'), 'true', 'Repositories is the filled pill');
  await settle();
  await page.close();
});

await check('compact rail: Repos opens a flyout of Repositories and Issues', async () => {
  const { page, settle } = await open('/notshared/notes');
  await page.getByRole('button', { name: 'Collapse the sidebar' }).click();
  const git = page.getByTestId('sidebar-flyout-git');
  await git.waitFor();
  await git.hover();
  const menu = page.getByTestId('sidebar-flyout-git-menu');
  await menu.waitFor();
  assert.ok((await menu.innerText()).includes('Repositories'), 'Repositories in Git flyout');
  assert.ok((await menu.innerText()).includes('Issues'), 'Issues in Git flyout');
  await settle();
  await page.close();
});

await check('German Repos chrome uses the main sidebar, without a second LosOS Repos bar', async () => {
  const { page, settle } = await open('/notshared/notes', { locale: 'de-DE' });
  const sections = page.getByRole('navigation', { name: 'Bereiche', exact: true });
  await sections.getByRole('link', { name: 'Repos', exact: true }).waitFor();
  await sections.getByRole('link', { name: 'Repositorys' }).waitFor();
  assert.equal(await page.locator('header').filter({ hasText: 'LosOS Repos' }).count(), 0);
  await page.getByTestId('git-repo-nav').waitFor();
  if (Bun.env.GIT_SHOTS) {
    await page.getByTestId('sidebar-box-name').getByText('mattbox').waitFor().catch(() => {});
    await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/repo-de.png`, fullPage: false });
    const list = page.url().replace(/\/repos\/notshared\/notes.*/, '/repos/');
    await page.goto(list);
    await page.getByRole('link', { name: 'notes' }).waitFor();
    await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/repos-de.png`, fullPage: false });
    await page.getByRole('button', { name: 'Seitenleiste einklappen' }).click();
    await page.getByTestId('sidebar-flyout-git').hover();
    await page.getByTestId('sidebar-flyout-git-menu').waitFor();
    await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/rail-git-de.png`, fullPage: false });
  }
  await settle();
  await page.close();
});

await check('on a phone LosOS Repos is inside the shell: the app bar along the bottom, Repos\'s own places in More', async () => {
  const { page, settle } = await open('/notshared/notes/pulls/3', { viewport: { width: 390, height: 844 } });
  // Folded into the main shell (src/App.tsx): the phone bar is the app's,
  // not a second LosOS Repos bar; Git's own places live in the app sidebar.
  const bar = page.getByRole('navigation', { name: 'Main places', exact: true });
  await bar.waitFor();
  const box = await bar.boundingBox();
  assert.ok(Math.abs(box!.y + box!.height - 844) <= 1, `the bar is not on the bottom edge: ${JSON.stringify(box)}`);
  // Git's own repository places are in-page tabs (the main sidebar holds Repositories / Issues).
  await page.getByTestId('git-repo-nav').getByRole('link', { name: 'Pull requests' }).waitFor();
  // no sideways scroll on a phone
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.ok(wide <= 0, `the page scrolls sideways by ${wide}px`);
  await settle();
  await page.close();
});

await browser.close();
await closeServer();
finish();
