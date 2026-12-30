/* LosOS Repos's Markdown renderer: the "md" flavour through losos-mdx and the
 * shadcn base CodeBlock. Fenced code becomes a CodeBlock, ```suggestion becomes
 * a review suggestion figure (including inside a thread), issue refs and
 * @mentions get their link/chip shapes when the tracker passes its keys, unsafe
 * links are unwrapped, table alignment is classes (CSP-safe), and a raw script
 * stays inert.
 *
 *   bun tests/repos-mdx.browser.ts
 *
 * The Git renderer needs the browser: it loads the WASM parser and reads the
 * sanitized HTML with DOMParser, neither of which exists in the Bun process.
 * So the page-level checks use the same /repos/api/v1/ stand-in as git.browser.ts,
 * and only the ref/chip shapes (a pure React function with no DOMParser) are
 * rendered statically, the way spa-code-blocks.browser.ts renders components. */

import * as React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { MemoryRouter } from 'react-router-dom';
import { type Page, type Route } from 'playwright';

declare global {
  interface Window {
    __violations: string[];
    __owned?: unknown;
  }
}

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { refs } from '../src/repos/markdown-html.tsx';

const HEAD = 'b'.repeat(40);
const BASE = 'a'.repeat(40);
const ME = { id: 1, login: 'notshared', full_name: 'Matus', email: 'm@box', is_admin: true, is_bot: false };
const REPO = {
  id: 7,
  owner: { login: 'notshared' },
  name: 'notes',
  full_name: 'notshared/notes',
  description: 'Notes from the garden',
  private: true,
  visibility: 'private',
  default_branch: 'main',
  empty: false,
  fork: false,
  clone_url: 'https://mattbox.local/repos/notshared/notes.git',
  created: '2026-10-20T10:00:00Z',
  updated: '2026-10-21T09:00:00Z',
  permissions: { admin: true, push: true, pull: true },
};
const PATCH = [
  '@@ -1,3 +1,4 @@',
  ' # Notes',
  '-Tomatoes in May.',
  '+Tomatoes in April.',
  '+Beans in May.',
  ' Water every evening.',
  '',
].join('\n');
const FILE = {
  type: 'file',
  name: 'main.rs',
  path: 'src/main.rs',
  sha: 'f'.repeat(40),
  commit: HEAD,
  size: 24,
  binary: false,
  truncated: false,
  text: 'fn main() {\n    println!("hi");\n}\n',
};

interface Call { method: string; path: string; body: unknown; }

function model() {
  return {
    pull: {
      number: 3,
      title: 'Plant earlier',
      body: [
        'Hello @eva, see LOS-12.',
        '',
        '| name | value |',
        '| :--- | ---: |',
        '| left | 1 |',
        '',
        '```ts',
        'const x: number = 1;',
        '```',
        '',
        '```suggestion',
        'Tomatoes in April.',
        '```',
        '',
        '<script>window.__owned = 1</script> [bad](javascript:alert(1))',
      ].join('\n'),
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
      head: { ref: 'plant-earlier', sha: HEAD },
      base: { ref: 'main', sha: BASE },
      merge_base: BASE,
      ahead_by: 1,
      behind_by: 0,
      mergeable: true,
      conflicts: [] as string[],
      fast_forward: true,
      reviewers: [] as unknown[],
      worktree: null,
      comments: 0,
      review_comments: 1,
      can_merge: true,
      permission: 'admin',
    },
    /* A review thread whose root comment is itself a suggestion. */
    lines: [{
      id: 11,
      review_id: 5,
      in_reply_to: null,
      user: { login: 'eva' },
      path: 'README.md',
      line: 3,
      side: 'new',
      commit_id: HEAD,
      body: 'Warmer soil in April:\n\n```suggestion\nTomatoes in April.\n```\n',
      resolved: false,
      resolved_by: null as { login: string } | null,
      created_at: '2026-10-21T08:31:00Z',
    }],
    reviews: [{
      id: 5, user: { login: 'eva' }, state: 'commented', body: '',
      commit_id: HEAD, submitted_at: '2026-10-21T08:31:00Z',
    }],
    repo: { ...REPO, chat_room: null as string | null },
    calls: [] as Call[],
  };
}

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* The same stand-in shape git.browser.ts walks: the shell's side channels,
 * then the Git API under /repos/api/v1. A check that used paths the app never
 * asks for (/me, /projects, /pulls/3/diff) loads an error page and waits on a
 * comment that is never rendered. */
async function open(path: string): Promise<{ page: Page; m: ReturnType<typeof model>; settle: () => Promise<void> }> {
  const m = model();
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  page.setDefaultTimeout(15000);
  page.setDefaultNavigationTimeout(30000);
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(e.violatedDirective));
  });
  await page.route('**/api/profiles', (route) =>
    json(route, 200, {
      people: [
        { name: 'eva', displayName: 'Eva', pronouns: '', about: '', accent: 'rose', accentChosen: true, picture: null, banner: null },
        { name: 'matus', displayName: 'Matus', pronouns: '', about: '', accent: 'teal', accentChosen: true, picture: null, banner: null },
      ],
    }),
  );
  await page.route('**/api/chat', (route) => json(route, 200, { available: true }));
  const api = '/repos/api/v1';
  await page.route(`**${api}/**`, (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname.slice(api.length);
    const method = req.method();
    if (method !== 'GET') m.calls.push({ method, path: p, body: req.postDataJSON?.() ?? null });
    const r = '/repos/notshared/notes';
    if (p === '/user') return json(route, 200, ME);
    if (p === '/matrix/session' && method === 'POST') return json(route, 200, { token: 'chat-tok', login: 'eva' });
    if (p === '/user/repos') return json(route, 200, [REPO]);
    if (p === r) return json(route, 200, m.repo);
    if (p === `${r}/collaborators`)
      return json(route, 200, [{ id: 2, login: 'eva', full_name: 'Eva', email: '', is_admin: false, is_bot: false, permission: 'write' }]);
    if (p === `${r}/branches`)
      return json(route, 200, [
        { name: 'main', default: true, commit: { sha: BASE, subject: 'First notes', date: '2026-10-20T10:00:00Z', author: 'Matus' } },
        { name: 'plant-earlier', default: false, commit: { sha: HEAD, subject: 'Plant earlier', date: '2026-10-21T08:00:00Z', author: 'Eva' } },
      ]);
    if (p === `${r}/contents`)
      return json(route, 200, {
        type: 'dir', path: '', commit: BASE,
        entries: [{ name: 'README.md', path: 'README.md', type: 'file', sha: 'c'.repeat(40), size: 52 }],
      });
    if (p === `${r}/contents/src/main.rs`) return json(route, 200, FILE);
    if (p === `${r}/readme`) return json(route, 200, { ...FILE, name: 'README.md', path: 'README.md', text: '# Notes\n' });
    if (p === `${r}/pulls/3`) return json(route, 200, m.pull);
    if (p === `${r}/pulls/3/files`)
      return json(route, 200, [{ filename: 'README.md', previous_filename: null, status: 'modified', additions: 2, deletions: 1, binary: false, patch: PATCH, too_large: false }]);
    if (p === `${r}/issues/3/comments`) return json(route, 200, []);
    if (p === `${r}/pulls/3/reviews`) return json(route, 200, m.reviews);
    if (p === `${r}/pulls/3/comments`) return json(route, 200, m.lines);
    if (p === `${r}/commits/${HEAD}/statuses`) return json(route, 200, { state: 'success', statuses: [] });
    if (p === `${r}/pulls/3/ai-review`) return json(route, 200, { state: 'idle' });
    if (p === `${r}/ai-review`)
      return json(route, 200, { enabled: true, available: true, model: 'qwen2.5-coder:1.5b', reviewer: { login: 'losos-reviewer' }, canChange: true });
    if (p === `${r}/worktrees`) return json(route, 200, []);
    return json(route, 404, { message: `no stand-in for ${method} ${p}` });
  });
  await page.goto(`${origin}/repos${path}`);
  await page.waitForLoadState('networkidle');
  const atLoad = await page.evaluate(() => window.__violations);
  assert.deepEqual(atLoad, [], `CSP violations at load: ${JSON.stringify(atLoad)}`);
  const settle = async () => {
    const violations = (await page.evaluate(() => window.__violations)).slice(atLoad.length);
    assert.deepEqual(violations, [], `CSP violations: ${JSON.stringify(violations)}`);
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
  };
  return { page, m, settle };
}

console.log('LosOS Repos MDX checks');

/* The pure React part: Git's own Markdown calls this without issueKeys, but
 * the tracker passes them and that is the shape worth pinning. No DOMParser
 * and no WASM here, so it renders in-process like the other component checks. */
await check('issue refs and @mentions get their link and chip shapes with tracker keys', async () => {
  const ctx = { issueKeys: new Set(['LOS']), t: (key: string) => key };
  const html = renderToStaticMarkup(
    React.createElement(MemoryRouter, null, ...refs('Hello @eva, see LOS-12.', 't0', ctx)),
  );
  assert.match(html, /data-issue-ref="true"/);
  assert.match(html, /href="\/repos\/issues\/LOS-12"/);
  assert.match(html, /data-mention="true".*>eva</);
});

await check('Git Markdown renders fences as CodeBlock, suggestions, safe tables, and unwraps unsafe links', async () => {
  const { page, settle } = await open('/notshared/notes/pulls/3');
  const body = page.locator('[data-comment]').first();
  await body.locator('[data-markdown]').waitFor();
  await body.getByText('Hello', { exact: false }).waitFor();

  // Without tracker keys Git keeps these as text; the linked/chipped form is
  // checked statically above.
  await body.getByText('LOS-12').waitFor();
  await body.getByText('@eva').waitFor();

  const codeBlock = body.locator('[data-code-block]');
  await codeBlock.waitFor();
  assert.equal(await codeBlock.getAttribute('data-slot'), 'code-block');
  assert.equal(await codeBlock.getAttribute('data-size'), 'sm');
  assert.equal(await codeBlock.locator('[data-slot="code-block-title"]').textContent(), 'ts');
  const copyButton = codeBlock.locator('[data-slot="code-block-copy-button"]');
  assert.equal(await copyButton.count(), 1);
  // An sm CodeBlock keeps the icon-xs hit target (24px, no padding) and scales
  // the icon down to the sm token (14px), not the 24px icon default.
  const copySize = await copyButton.evaluate((el) => {
    const button = getComputedStyle(el);
    const icon = el.querySelector('svg');
    const svg = icon === null ? null : getComputedStyle(icon);
    return {
      width: button.width, height: button.height, padding: button.padding,
      iconWidth: svg?.width ?? null, iconHeight: svg?.height ?? null,
    };
  });
  assert.deepEqual(copySize, {
    width: '24px', height: '24px', padding: '0px', iconWidth: '14px', iconHeight: '14px',
  });
  assert.equal(await codeBlock.locator('[data-slot="code-block-content"]').count(), 1);

  const suggestion = body.locator('[data-suggestion]');
  await suggestion.waitFor();
  await suggestion.locator('figcaption').waitFor();
  assert.match(await suggestion.innerText(), /Tomatoes in April\./);

  const ths = body.locator('th');
  assert.equal(await ths.count(), 2);
  assert.ok((await ths.nth(0).getAttribute('class'))?.includes('text-left'));
  assert.ok((await ths.nth(1).getAttribute('class'))?.includes('text-right'));
  for (const th of await ths.all()) assert.equal(await th.getAttribute('style'), null);

  // The crate maps javascript: to "#", which draw() unwraps: no link, no
  // script element, and no execution.
  assert.equal(await page.evaluate(() => window.__owned), undefined);
  assert.equal(await body.locator('a', { hasText: 'bad' }).count(), 0);
  assert.equal(await body.locator('script').count(), 0);

  await settle();
  await page.close();
});

await check('a suggestion fence inside a review thread renders as [data-thread] [data-suggestion]', async () => {
  const { page, settle } = await open('/notshared/notes/pulls/3/files');
  await page.locator('[data-file-diff="README.md"]').waitFor();
  const thread = page.locator('[data-thread="11"]');
  await thread.waitFor();
  const suggestion = thread.locator('[data-suggestion]');
  await suggestion.waitFor();
  await suggestion.locator('figcaption').waitFor();
  assert.match(await suggestion.locator('code').innerText(), /Tomatoes in April\./);
  assert.equal(await page.locator('[data-thread="11"] [data-suggestion]').count(), 1);
  await settle();
  await page.close();
});

await check('source-file viewer uses CodeBlock line numbers with line anchors', async () => {
  const { page, settle } = await open('/notshared/notes/blob/src/main.rs');
  const file = page.locator('[data-file]');
  await file.waitFor();
  const block = file.locator('[data-slot="code-block-content"][data-numbered]');
  await block.waitFor();
  assert.equal(await file.locator('#L1').count(), 1);
  assert.equal(await file.locator('#L2').count(), 1);
  assert.equal(await file.locator('#L3').count(), 1);
  assert.match(await file.locator('#L1').innerText(), /fn main\(\)/);
  assert.match(await file.locator('#L2').innerText(), /println!/);
  await settle();
  await page.close();
});

await browser.close();
await closeServer();
finish();
