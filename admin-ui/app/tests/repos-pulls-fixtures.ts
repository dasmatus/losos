/* The stand-in pull requests behind tests/repos-pulls.browser.ts: a stack
 * of four with a branch in it, each way checks can end, and closed ones. */

import { fixtureMe, fixtureRepo } from './repos-fixtures.ts';

type Counts = Partial<Record<'success' | 'failure' | 'pending' | 'cancelled' | 'skipped', number>>;

export function login(name: string) {
  return { login: name, is_bot: null, full_name: null };
}

function checks(state: string, counts: Counts) {
  const each = { success: 0, failure: 0, pending: 0, cancelled: 0, skipped: 0, ...counts };
  return { state, total: Object.values(each).reduce((sum, n) => sum + n, 0), ...each };
}

function label(id: number, name: string, color: string) {
  return { id, name, color, description: '' };
}

/** `hours` ago, as the box writes a time. */
function ago(hours: number): string {
  return new Date(Date.now() - hours * 3_600_000).toISOString();
}

interface Given {
  number: number;
  title: string;
  head: string;
  base?: string;
  hours: number;
  by?: string;
  labels?: ReturnType<typeof label>[];
  assignees?: string[];
  merged?: boolean;
  closed?: boolean;
  draft?: boolean;
  overview?: object;
}

function pull({ number, title, head, base = 'main', hours, by = 'notshared', labels = [], assignees = [], merged = false, closed = merged, draft = false, overview = {} }: Given) {
  return {
    number,
    title,
    body: '',
    user: login(by),
    state: closed ? 'closed' : 'open',
    labels,
    assignees: assignees.map(login),
    created_at: ago(hours),
    updated_at: ago(hours / 2),
    closed_at: closed ? ago(hours / 2) : null,
    html_url: `/repos/notshared/notes/pulls/${number}`,
    assets: [],
    pull_request: { head, base, merged, draft, merge_commit_sha: null },
    overview: { checks: null, comments: 0, review: null, linked_issues: 1, stack: null, ...overview },
  };
}

export type StandInPull = ReturnType<typeof pull>;

export function openPulls(): StandInPull[] {
  const [ui, bug, soil] = [label(1, 'admin-ui', '#1f9e8f'), label(2, 'bug', 'd73a4a'), label(3, 'repos', '#8250df')];
  const at = (place: number, size: number) => ({ place, size });
  return [
    pull({ number: 24, title: 'feat(repos): write issues with the input bar of LosOS Chat', head: 'input-bar', base: 'no-spinner', hours: 0.4, labels: [soil], overview: { stack: at(3, 3), checks: checks('pending', { success: 21, pending: 18 }), review: 'requested' } }),
    pull({ number: 23, title: 'feat(admin-ui): open wikis, profiles and Diagrams without a loading screen', head: 'wikis', base: 'keep-page', hours: 1, labels: [ui], assignees: ['eva'], overview: { stack: at(2, 2), checks: checks('cancelled', { success: 34, cancelled: 2 }) } }),
    pull({ number: 22, title: 'feat(admin-ui): open LosOS Cloud without a page load or a spinner', head: 'no-spinner', base: 'keep-page', hours: 2, labels: [ui, soil], assignees: ['notshared', 'eva'], overview: { stack: at(2, 3), checks: checks('success', { success: 38 }), review: 'approved', comments: 4 } }),
    pull({ number: 21, title: 'feat(admin-ui): keep the page on screen until the next one is ready', head: 'keep-page', hours: 3, labels: [ui], assignees: ['notshared'], overview: { stack: at(1, 3), checks: checks('failure', { success: 30, failure: 5, cancelled: 2, skipped: 1 }), review: 'changes_requested', comments: 11, linked_issues: 2 } }),
    pull({ number: 19, title: 'fix(lososd): recover from files a power cut emptied', head: 'power-cut', hours: 30, by: 'eva', labels: [bug], overview: { checks: checks('success', { success: 36, skipped: 3 }), comments: 1 } }),
    pull({ number: 12, draft: true, title: 'Beans in May', head: 'beans', hours: 400, by: 'eva', overview: { linked_issues: null } }),
  ];
}

function closedPulls(): StandInPull[] {
  return [
    pull({ number: 18, title: 'docs: say how a wiki is cloned', head: 'wiki-clone', hours: 60, merged: true, overview: { checks: checks('success', { success: 12 }), review: 'approved' } }),
    pull({ number: 17, title: 'Peas in March', head: 'peas', hours: 90, by: 'eva', closed: true }),
  ];
}

/** The stack #22 sees. */
function standInStack() {
  return [21, 22, 24].map((number, i) => ({ number, title: openPulls().find((p) => p.number === number)!.title, place: i + 1 }));
}

/** #22 as its own page reads it. */
function standInPage() {
  const one = openPulls().find((p) => p.number === 22)!;
  return {
    ...one,
    body: 'Cloud opens in the page that is already there.',
    merged: false,
    merged_by: null,
    merged_at: null,
    merge_commit_sha: null,
    head: { ref: one.pull_request.head, sha: null },
    base: { ref: one.pull_request.base, sha: null },
    merge_base: null,
    ahead_by: 2,
    behind_by: 0,
    mergeable: true,
    conflicts: [],
    fast_forward: true,
    reviewers: [{ login: 'eva', is_bot: false, state: 'approved', commit_id: null, previous: null, requested: false, code_owner: false }],
    worktree: null,
    comments: 0,
    review_comments: 0,
    can_merge: true,
    permission: 'admin',
  };
}

/** What the box answers at `path`, or nothing where there is no stand-in. */
export function answerPulls(path: string, query: URLSearchParams, more: StandInPull[]): unknown {
  const r = '/repos/notshared/notes';
  const open = [...openPulls(), ...more];
  switch (path) {
    case '/user':
      return fixtureMe();
    case r:
      return fixtureRepo();
    case `${r}/pulls`:
      return query.get('state') === 'closed' ? closedPulls() : open;
    case `${r}/pulls/counts`:
      return { open: open.length, closed: 1233 };
    case `${r}/pulls/22`:
      return standInPage();
    case `${r}/pulls/22/stack`:
      return standInStack();
    case `${r}/issues/22/comments`:
    case `${r}/pulls/22/comments`:
    case `${r}/pulls/22/reviews`:
    case `${r}/collaborators`:
      return [];
    default:
      return undefined;
  }
}
