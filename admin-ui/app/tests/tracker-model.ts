/* The tracker's stand-in data: one project (BT) and its issues, and how
 * the stand-in API filters and changes them. */

import type { Issue, Model, Project, State } from './tracker-types.ts';

export function now(): string {
  return '2026-10-22T08:00:00Z';
}

export function states(): State[] {
  return (
    [
      ['Backlog', 'backlog'],
      ['Todo', 'unstarted'],
      ['In Progress', 'started'],
      ['In Review', 'started'],
      ['Done', 'done'],
      ['Canceled', 'canceled'],
    ] as const
  ).map(([name, category], i) => ({ id: i + 1, projectId: 1, name, category, color: '', position: i }));
}

export function labels() {
  return [
    { id: 1, name: 'bug', color: '#d1453b', description: '' },
    { id: 2, name: 'docs', color: '#2f7de1', description: '' },
  ];
}

export function model(permission = 'admin'): Model {
  const project: Project = {
    id: 1,
    key: 'BT',
    name: 'Backup tool',
    description: '',
    color: '',
    lead: 'notshared',
    visibility: 'private',
    archived: false,
    created: now(),
    updated: now(),
    repos: [{ owner: 'notshared', name: 'backup-tool', defaultBranch: 'main' }],
    permission,
    states: states(),
    labels: labels(),
    cycles: [],
    counts: { total: 3, open: 3, started: 1 },
    members: [],
  };
  const issue = (number: number, title: string, state: number, extra: Partial<Issue> = {}): Issue => ({
    id: number,
    projectId: 1,
    key: `BT-${number}`,
    number,
    title,
    body: '',
    state: states()[state]!,
    priority: 0,
    estimate: null,
    assignee: 'notshared',
    creator: 'notshared',
    cycleId: null,
    parentId: null,
    parentKey: null,
    due: null,
    sort: number,
    repo: { owner: 'notshared', name: 'backup-tool', number },
    labels: [],
    comments: 0,
    children: 0,
    childrenClosed: 0,
    created: now(),
    updated: now(),
    startedAt: null,
    completedAt: null,
    canceledAt: null,
    url: `/repos/issues/BT-${number}`,
    ...extra,
  });
  return {
    project,
    issues: [
      issue(1, 'Restore one folder at a time', 2, { priority: 2, labels: [labels()[0]!] }),
      issue(2, 'Warn when the disk is nearly full', 1, {
        priority: 1,
        body: 'Free space below 10 %.\n\n<script>window.__owned = 1</script> [bad](javascript:alert(1))',
      }),
      issue(3, 'Write the restore guide', 1, { assignee: 'eva', labels: [labels()[1]!] }),
    ],
    calls: [],
    next: 4,
    pins: null,
    puts: [],
  };
}

export function detail(m: Model, i: Issue) {
  const { comments, children, ...rest } = i;
  return {
    ...rest,
    project: m.project,
    comments: [],
    children: [],
    activity: [{ id: 1, actor: i.creator, kind: 'created', detail: {}, created: now() }],
    relations: [],
    links: [],
    subscribers: [i.creator],
    subscribed: true,
    permission: m.project.permission,
  };
}

export function matches(i: Issue, q: URLSearchParams): boolean {
  const list = (k: string) => (q.get(k) ?? '').split(',').filter((v) => v !== '');
  const cat = list('category');
  if (cat.includes('active') && ['done', 'canceled'].includes(i.state.category)) return false;
  const assignee = list('assignee');
  if (assignee.includes('me') && i.assignee !== 'notshared') return false;
  const keys = list('key');
  if (keys.length > 0 && !keys.includes(i.key)) return false;
  const text = q.get('q');
  if (text && !i.title.toLowerCase().includes(text.toLowerCase())) return false;
  return true;
}

export function apply(_m: Model, i: Issue, body: Record<string, unknown>): void {
  if (typeof body.state === 'number' && states().some((s) => s.id === body.state)) i.state = states().find((s) => s.id === body.state)!;
  if (typeof body.priority === 'number') i.priority = body.priority;
  if (typeof body.sort === 'number') i.sort = body.sort;
  if (body.assignee === null || typeof body.assignee === 'string') i.assignee = body.assignee;
}
