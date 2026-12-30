/* The stand-in box of tests/repos-talk.browser.ts: a repository with one
 * pull request that can be written on, answered the way
 * backend/src/forge/pulls/ does. */

import type { Page, Route } from 'playwright';
import { fixtureBase, fixtureHead, fixtureMe, fixturePatch, fixtureRepo } from './repos-fixtures.ts';

/** The stub's answer to one request: a status and its JSON. */
type Said = [number, unknown];

/** One thing the page wrote. */
type Call = { method: string; path: string; body: any };

/** How the pull request is when the page opens. */
export type Start = { permission?: string; check?: string; checks?: Record<string, string>; draft?: boolean; auto?: Record<string, unknown> | null; body?: string };

/** A picture of the page in $TALK_SHOTS, when that is set. */
export async function shot(page: Page, name: string): Promise<void> {
  const dir = Bun.env.TALK_SHOTS;
  if (dir === undefined) return;
  await page.waitForTimeout(400); // menus and tooltips fade in
  await page.screenshot({ path: `${dir}/${name}.png` });
}

export class TalkBox {
  private readonly calls: Call[] = [];
  private readonly permission: string;
  private readonly checks: Record<string, string>;
  private draft: boolean;
  private auto: Record<string, unknown> | null;
  private title = 'Plant earlier';
  private base = 'main';
  private body: string;
  private static readonly text = 'Moves the tomatoes a month earlier.\n\nCloses #4, after `#5` and other/garden#6.';
  private labels = [this.label('garden')];
  private assignees = [{ login: 'eva' }];
  private comments = [
    { id: 21, user: { login: 'eva' }, body: 'See #7 and NOT-2.', created_at: '2026-10-21T08:40:00Z', updated_at: '2026-10-21T08:40:00Z', edited_at: null as string | null },
    { id: 22, user: { login: 'notshared' }, body: 'It is warm enowgh.', created_at: '2026-10-21T08:50:00Z', updated_at: '2026-10-21T08:50:00Z', edited_at: null as string | null },
  ];
  private lines = [this.line(11, 'eva', 'Beans need warmer soil.', null), this.line(12, 'notshared', 'They get it.', 11)];

  constructor({ permission = 'admin', check = 'pending', checks = { 'CI / test': check }, draft = false, auto = null, body = TalkBox.text }: Start = {}) {
    this.body = body;
    this.permission = permission;
    this.checks = checks;
    this.draft = draft;
    this.auto = auto;
  }

  /** Everything the page has written so far. */
  written(): readonly Call[] {
    return this.calls;
  }

  private label(name: string) {
    return { id: name.length, name, color: name === 'garden' ? '#3a9a5b' : '#2f7de1', description: '' };
  }

  private line(id: number, login: string, body: string, to: number | null) {
    return {
      id, review_id: to === null ? 5 : null, in_reply_to: to, user: { login }, path: 'README.md', line: 3, side: 'new',
      commit_id: fixtureHead(), body, resolved: false, resolved_by: null, created_at: '2026-10-21T08:31:00Z', edited_at: null as string | null,
    };
  }

  private pull() {
    const may = this.permission === 'admin' || this.permission === 'write';
    return {
      number: 3, title: this.title, body: this.body, user: { login: 'eva' }, state: 'open',
      created_at: '2026-10-21T08:00:00Z', updated_at: '2026-10-21T08:30:00Z', closed_at: null, html_url: '/repos/notshared/notes/pulls/3', assets: [],
      labels: this.labels, assignees: this.assignees,
      pull_request: { head: 'plant-earlier', base: this.base, merged: false, draft: this.draft, merge_commit_sha: null },
      merged: false, merged_by: null, merged_at: null, merge_commit_sha: null,
      head: { ref: 'plant-earlier', sha: fixtureHead() }, base: { ref: this.base, sha: fixtureBase() }, merge_base: fixtureBase(),
      ahead_by: 2, behind_by: 0, mergeable: true, conflicts: [], fast_forward: true, reviewers: [], worktree: null,
      comments: this.comments.length, review_comments: this.lines.length, can_merge: may && !this.draft, permission: this.permission,
      auto_merge: this.auto, closes: [{ key: 'NOT-4', title: 'Tomatoes ripen too late', closed: false }],
    };
  }

  private compare() {
    const commit = (sha: string, subject: string) => ({ sha, author: { name: 'Eva', email: 'eva@box' }, date: '2026-10-21T08:00:00Z', subject, body: '' });
    return {
      base: { ref: 'main', sha: fixtureBase() }, head: { ref: 'plant-earlier', sha: fixtureHead() }, merge_base: fixtureBase(),
      ahead_by: 2, behind_by: 0, mergeable: true, commits: [commit('1'.repeat(40), 'Plant the tomatoes in April'), commit(fixtureHead(), 'Water them')],
      files: this.files(), template: '## What\n\n## How it was tried\n',
    };
  }

  private files() {
    return [{ filename: 'README.md', previous_filename: null, status: 'modified', additions: 2, deletions: 1, binary: false, patch: fixturePatch(), too_large: false }];
  }

  private edit(body: any): Said {
    this.title = body.title ?? this.title;
    this.body = body.body ?? this.body;
    this.base = body.base ?? this.base;
    this.draft = body.draft ?? this.draft;
    return [200, this.pull()];
  }

  /** What is written on the pull request. */
  private write(method: string, p: string, body: any): Said | null {
    const id = Number(p.split('/').at(-1));
    if (p === '/pulls' && method === 'POST') return [201, this.edit({ title: body.title, body: body.body, draft: body.draft ?? false })[1]];
    if (p === '/pulls/3' && method === 'PATCH') return this.edit(body);
    if (p === '/pulls/3/labels') this.labels = body.labels.map((name: string) => this.label(name));
    else if (p === '/pulls/3/assignees') this.assignees = body.assignees.map((login: string) => ({ login }));
    else if (p === '/pulls/3/auto-merge') {
      this.auto = method === 'DELETE' ? null : { user: { login: 'notshared' }, style: body.style, delete_branch: body.delete_branch, since: '2026-10-21T09:00:00Z', waits_for: 'checks' };
    } else {
      const lines = p.startsWith('/pulls/comments/');
      const list: { id: number; body: string; edited_at: string | null }[] = lines ? this.lines : this.comments;
      const at = list.findIndex((c) => c.id === id);
      if (at < 0) return null;
      if (method === 'DELETE') return list.splice(at, 1) && [204, null];
      Object.assign(list[at]!, { body: body.body, edited_at: '2026-10-21T09:05:00Z' });
      return [200, list[at]];
    }
    return [200, this.pull()];
  }

  private read(p: string): Said | null {
    switch (p) {
      case '':
        return [200, { ...fixtureRepo(), chat_room: null }];
      case '/pulls/3':
        return [200, this.pull()];
      case '/pulls':
        return [200, [this.pull()]];
      case '/pulls/3/comments':
        return [200, this.lines];
      case '/pulls/3/files':
        return [200, this.files()];
      case '/pulls/3/reviews':
        return [200, []];
      case '/issues/3/comments':
        return [200, this.comments];
      case '/issues/7':
        return [200, { ...this.pull(), number: 7, key: null, pull_request: { head: 'x', base: 'main', merged: false, draft: false, merge_commit_sha: null } }];
      case '/labels':
        return [200, [this.label('garden'), this.label('docs')]];
      case '/collaborators':
        return [200, [{ id: 2, login: 'eva', full_name: 'Eva', email: '', is_admin: false, is_bot: false, permission: 'write' }]];
      case '/branches':
        return [200, ['main', 'plant-earlier', 'winter'].map((name) => ({ name, default: name === 'main', commit: { sha: fixtureBase(), subject: name, date: null, author: null } }))];
      case '/ai-review':
        return [200, { enabled: false, available: false, model: null, reviewer: { login: 'losos-reviewer', full_name: 'LosOS Reviewer' }, canChange: true }];
      case `/commits/${fixtureHead()}/statuses`: {
        const statuses = Object.entries(this.checks).map(([context, state]) => ({ context, state, description: 'Running', targetUrl: null, creator: 'ci', created: '', updated: '' }));
        return [200, { state: 'pending', statuses }];
      }
      default:
        return p.startsWith('/compare/') ? [200, this.compare()] : null;
    }
  }

  private projects() {
    const project = { id: 1, key: 'NOT', name: 'Notes', description: '', visibility: 'private', lead: null, repo: null, states: [], labels: [], members: [] };
    return { me: 'notshared', projects: [project], views: [], unread: 0, assigned: 0, people: [], ai: false, today: '2026-10-21' };
  }

  private answer(route: Route): Promise<void> {
    const req = route.request();
    const path = new URL(req.url()).pathname.replace('/repos/api/v1', '');
    const method = req.method();
    const repo = '/repos/notshared/notes';
    let said: Said | null = null;
    if (path === '/user') said = [200, fixtureMe()];
    else if (path.startsWith('/tracker')) said = [200, this.projects()];
    else if (path.startsWith(repo)) {
      const p = path.slice(repo.length);
      const body = method === 'GET' ? null : (req.postDataJSON?.() ?? null);
      if (method !== 'GET') this.calls.push({ method, path: p, body });
      said = method === 'GET' ? this.read(p) : this.write(method, p, body);
    }
    const [status, body] = said ?? [404, { message: `no stand-in for ${method} ${path}` }];
    return route.fulfill({ status, contentType: 'application/json', body: status === 204 ? '' : JSON.stringify(body) });
  }

  async stand(page: Page): Promise<void> {
    const json = (body: unknown) => (route: Route) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
    const face = (name: string, displayName: string, accent: string) => ({ name, displayName, pronouns: '', about: '', accent, accentChosen: true, picture: null, banner: null });
    await page.route('**/api/**', json({}));
    await page.route('**/api/health', json({ ok: true }));
    await page.route('**/api/me', json({ name: 'matus', displayName: 'Matus', groups: ['losos-admins'], admin: true, spareKey: false, sections: ['storage', 'apps'], shared: [] }));
    await page.route('**/api/profiles', json({ people: [face('eva', 'Eva', 'rose'), face('matus', 'Matus', 'teal')] }));
    await page.route('**/repos/api/v1/**', (route) => this.answer(route));
  }
}
