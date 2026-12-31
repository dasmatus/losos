/* LosOS Repos as the walk through its pages finds it
 * (repos-no-waiting.browser.ts): a repository, a pull request and a
 * project of issues, every answer late by the same time. */
import type { Page, Route } from 'playwright';
import { fixtureBase, fixtureHead, fixtureMe, fixturePatch, fixtureRepo } from './repos-fixtures.ts';
import { detail, matches, model } from './tracker-model.ts';
import { answerWalk } from './walk-box.ts';

export interface ReposBox {
  /** The paths asked since the last question, below /repos/api/v1. */
  asked(): string[];
  /** From here LosOS Repos says nothing at all. */
  silence(): void;
}

const file = {
  type: 'file', name: 'README.md', path: 'README.md', sha: 'c'.repeat(40), commit: fixtureBase(), size: 52, binary: false, truncated: false,
  text: '# Notes\n\nTomatoes in **May**.\n',
};
const folder = (path: string, entries: unknown[]) => ({ type: 'dir', path, commit: fixtureBase(), entries });
const pull = {
  number: 3, title: 'Plant earlier', body: 'Moves the *tomatoes*.', user: { login: 'eva' }, state: 'open', html_url: '/repos/notshared/notes/pulls/3',
  created_at: '2026-10-21T08:00:00Z', updated_at: '2026-10-21T08:30:00Z', closed_at: null,
  pull_request: { head: 'plant-earlier', base: 'main', merged: false, merge_commit_sha: null },
  merged: false, merged_by: null, merged_at: null, merge_commit_sha: null, merge_base: fixtureBase(),
  head: { ref: 'plant-earlier', sha: fixtureHead() }, base: { ref: 'main', sha: fixtureBase() },
  ahead_by: 1, behind_by: 0, mergeable: true, conflicts: [], fast_forward: true, reviewers: [], worktree: null,
  comments: 0, review_comments: 0, can_merge: true, permission: 'admin',
  labels: [], assignees: [], closes: [], auto_merge: null, changed_files: 1,
  overview: { checks: null, comments: 1, review: null, linked_issues: 0, stack: null },
};
const commit = { sha: fixtureHead(), author: { name: 'Eva', email: 'eva@box' }, date: '2026-10-21T08:00:00Z', subject: 'Plant earlier', body: '' };
const change = {
  filename: 'README.md', previous_filename: null, status: 'modified', additions: 2, deletions: 1, binary: false, patch: fixturePatch(), too_large: false,
};
const branch = (name: string, sha: string) => ({ name, default: name === 'main', commit: { sha, subject: 'First notes', date: '2026-10-20T10:00:00Z', author: 'Matus' } });
const tree = { id: 1, owner: { login: 'eva' }, computer: 'laptop', name: 'garden', branch: 'plant-earlier', head: fixtureHead(), branch_exists: true, behind_branch: false, updated_at: '2026-10-21T08:30:00Z' };
const m = model();

const answers: Record<string, unknown> = {
  '/user/repos': [fixtureRepo()],
  '/repos/search': { data: [{ ...fixtureRepo(), private: false, visibility: 'public' }] },
  '/repos/notshared/notes': fixtureRepo(),
  '/repos/notshared/notes/branches': [branch('main', fixtureBase()), branch('plant-earlier', fixtureHead())],
  '/repos/notshared/notes/contents': folder('', [
    { name: 'README.md', path: 'README.md', type: 'file', sha: file.sha, size: 52 },
    { name: 'beds', path: 'beds', type: 'dir', sha: 'd'.repeat(40), size: 0 },
  ]),
  '/repos/notshared/notes/contents/beds': folder('beds', [{ name: 'north.txt', path: 'beds/north.txt', type: 'file', sha: file.sha, size: 9 }]),
  '/repos/notshared/notes/contents/README.md': file,
  '/repos/notshared/notes/readme': file,
  '/repos/notshared/notes/commits': [commit],
  [`/repos/notshared/notes/commits/${fixtureHead()}`]: { ...commit, parents: [fixtureBase()], files: [change], branch: null },
  '/repos/notshared/notes/pulls': [pull],
  '/repos/notshared/notes/pulls/counts': { open: 1, closed: 0 },
  '/repos/notshared/notes/pulls/3': pull,
  '/repos/notshared/notes/pulls/3/stack': [],
  '/repos/notshared/notes/pulls/3/commits': [commit],
  '/repos/notshared/notes/pulls/3/files': [change],
  '/repos/notshared/notes/pulls/3/reviews': [],
  '/repos/notshared/notes/pulls/3/comments': [],
  '/repos/notshared/notes/issues/3/comments': [{ id: 1, user: { login: 'eva' }, body: 'Looks *dry*.', created_at: '2026-10-21T08:40:00Z', updated_at: '2026-10-21T08:40:00Z' }],
  '/repos/notshared/notes/collaborators': [],
  '/repos/notshared/notes/worktrees': [tree],
  '/repos/notshared/notes/compare/main...plant-earlier': {
    base: { ref: 'main', sha: fixtureBase() }, head: { ref: 'plant-earlier', sha: fixtureHead() }, merge_base: fixtureBase(),
    ahead_by: 1, behind_by: 0, mergeable: true, commits: [commit], files: [change],
  },
  '/tracker': {
    me: 'notshared', projects: [m.project], views: [], unread: 1, assigned: 2, people: [{ login: 'eva', fullName: 'Eva' }], ai: false, today: '2026-10-22',
  },
  '/tracker/repos/notshared/notes': m.project,
  '/tracker/inbox': { unread: 1, items: [{ id: 1, ticketId: 3, kind: 'assigned', actor: 'eva', detail: {}, created: '2026-10-22T08:00:00Z', read: false, issue: m.issues[0] }] },
};

function answer(path: string, query: URLSearchParams, me: unknown): unknown {
  if (path === '/user') return me;
  if (path === '/tracker/issues') return { issues: m.issues.filter((issue) => matches(issue, query)) };
  const issue = m.issues.find(({ key }) => path === `/tracker/issues/${key}`);
  return issue === undefined ? answers[path] : detail(m, issue);
}

/** `late` holds each answer back; `me` is null for a visitor. */
export async function answerRepos(page: Page, late: (path: string) => Promise<unknown>, me: unknown = fixtureMe()): Promise<ReposBox> {
  await answerWalk(page, 0);
  if (me === null) await page.route('**/api/me', (route) => refuse(route, 401));
  const seen: string[] = [];
  let silent = false;
  await page.route('**/repos/api/v1/**', async (route) => {
    const url = new URL(route.request().url());
    const path = url.pathname.slice('/repos/api/v1'.length);
    seen.push(path);
    if (silent) return;
    await late(path);
    const body = answer(path, url.searchParams, me);
    if (body === null) await refuse(route, 401);
    else if (body === undefined) await refuse(route, 404);
    // A page left early drops its question.
    else await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }).catch(() => {});
  });
  return { asked: () => seen.splice(0), silence: () => void (silent = true) };
}

function refuse(route: Route, status: number): Promise<void> {
  return route.fulfill({ status, contentType: 'application/json', body: '{"message":"refused"}' }).catch(() => {});
}
