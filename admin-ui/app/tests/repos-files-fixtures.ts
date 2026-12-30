/* The changed files behind tests/repos-files.browser.ts and
 * tests/repos-diff.unit.ts: one of every kind, a long list of them, and the
 * box's answers around them. */

import type { Page, Request, Route } from 'playwright';
import type { FileDiff } from '../src/repos/diff/file.ts';
import { shellRoutes } from './harness.ts';
import { fixtureBase, fixtureHead, fixtureMe, fixtureRepo } from './repos-fixtures.ts';

export function fixtureChange(over: Partial<FileDiff>): FileDiff {
  return {
    filename: 'a.txt',
    previous_filename: null,
    status: 'modified',
    additions: 0,
    deletions: 0,
    binary: false,
    patch: null,
    too_large: false,
    content_changed: true,
    mode_change: null,
    ...over,
  };
}

function rust(): string {
  return `@@ -1,12 +1,14 @@
 //! When each bed is watered.
 
-use std::time::Duration;
+use core::time::Duration;
 
 /* A bed is watered when its soil is dry,
-   and never while it rains.
+   and never while it rains, or on the day before
+   a storm that the forecast names.
  */
 pub struct Bed {
-    name: String,
+    name: &'static str,
     every: Duration,
+    storm: bool,
 }
@@ -30,7 +32,7 @@ impl Bed {
     /// Whether it wants water now.
     pub fn is_dry(&self, since: Duration) -> bool {
-        since > self.every
+        since > self.every && !self.storm
     }
 
     pub fn label(&self) -> String {
`;
}

function typescript(): string {
  return `@@ -0,0 +1,9 @@
+import { beds } from "./beds";
+
+/** The beds to water today,
+ *  the driest one first. */
+export function today(): string[] {
+  const dry = beds.filter((bed) => bed.dry > 3);
+  return dry.map(({ name }) => \`Water \${name}\`);
+}
+
`;
}

/** One file of every kind the page tells apart. */
export function fixtureFiles(): FileDiff[] {
  const change = fixtureChange;
  return [
    change({ filename: 'README.md', additions: 2, deletions: 1, patch: '@@ -1,3 +1,4 @@\n # Notes\n-Tomatoes in May.\n+Tomatoes in April.\n+Beans in May.\n Water every evening.\n' }),
    change({ filename: 'garden/core/src/bed.rs', additions: 6, deletions: 4, patch: rust() }),
    change({ filename: 'garden/core/src/old_plan.rs', status: 'deleted', deletions: 2, patch: '@@ -1,2 +0,0 @@\n-fn plan() {}\n-fn weed() {}\n' }),
    change({ filename: 'garden/pictures/beds.png', binary: true }),
    change({ filename: 'garden/pictures/shed.png', status: 'added', binary: true }),
    change({ filename: 'garden/web/today.ts', status: 'added', additions: 9, patch: typescript() }),
    change({ filename: 'garden/web/tomorrow.ts', previous_filename: 'garden/web/later.ts', status: 'renamed', content_changed: false }),
    change({ filename: 'seeds.db', binary: true }),
    change({ filename: 'water.sh', content_changed: false, mode_change: 'executable' }),
  ];
}

/** `count` files of `lines` added lines each, for a large pull request. */
export function fixtureManyFiles(count: number, lines: number): FileDiff[] {
  const patch = `@@ -0,0 +1,${lines} @@\n${Array.from({ length: lines }, (_, i) => `+let row_${i} = ${i};\n`).join('')}`;
  return Array.from({ length: count }, (_, i) =>
    fixtureChange({ filename: `crates/part-${String(i).padStart(3, '0')}/lib.rs`, status: 'added', additions: lines, patch }),
  );
}

export function fixtureComment(over: Record<string, unknown>) {
  return {
    id: 11,
    review_id: 5,
    in_reply_to: null,
    user: { login: 'eva' },
    path: 'garden/core/src/bed.rs',
    line: 33,
    side: 'new',
    commit_id: fixtureHead(),
    body: 'A storm two days away waters it too.',
    resolved: false,
    resolved_by: null,
    created_at: '2026-10-21T08:31:00Z',
    ...over,
  };
}

function pull(files: readonly FileDiff[]) {
  return {
    number: 3, title: 'Water before the storm', body: '', user: { login: 'eva' }, state: 'open',
    created_at: '2026-10-21T08:00:00Z', updated_at: '2026-10-21T08:30:00Z', closed_at: null, html_url: '/repos/notshared/notes/pulls/3',
    pull_request: { head: 'storm', base: 'main', merged: false, merge_commit_sha: null },
    merged: false, merged_by: null, merged_at: null, merge_commit_sha: null,
    head: { ref: 'storm', sha: fixtureHead() }, base: { ref: 'main', sha: 'c'.repeat(40) }, merge_base: fixtureBase(),
    ahead_by: 1, behind_by: 0, mergeable: true, conflicts: [], fast_forward: true, reviewers: [], worktree: null,
    comments: 0, review_comments: 1, changed_files: files.length, can_merge: true, permission: 'admin',
  };
}

/** Answers for one pull request that changes `files`. What the page writes
 *  goes to `wrote`, and the pictures it asks for to `pictures`. */
export async function answerFiles(page: Page, files: readonly FileDiff[], lines: object[], pictures: string[], wrote: unknown[]): Promise<void> {
  const json = (route: Route, status: number, body: unknown) =>
    route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
  await shellRoutes(page);
  await page.route('**/api/health', (route) => json(route, 200, { ok: true }));
  await page.route('**/api/profiles', (route) => json(route, 200, { people: [] }));
  const api = '/repos/api/v1';
  const repo = '/repos/notshared/notes';
  const answers: Record<string, (request: Request) => unknown> = {
    'GET /user': fixtureMe,
    [`GET ${repo}`]: fixtureRepo,
    [`GET ${repo}/pulls/3`]: () => pull(files),
    [`GET ${repo}/pulls/3/files`]: () => files,
    [`GET ${repo}/pulls/3/comments`]: () => lines,
    [`GET ${repo}/pulls/3/reviews`]: () => [],
    [`POST ${repo}/pulls/3/reviews`]: (request) => {
      wrote.push(request.postDataJSON());
      return { id: 6, user: { login: 'notshared' }, state: 'commented', body: '', commit_id: fixtureHead(), submitted_at: '2026-10-21T09:10:00Z' };
    },
  };
  await page.route(`**${api}/**`, (route) => {
    const request = route.request();
    const path = new URL(request.url()).pathname.slice(api.length);
    if (path.startsWith(`${repo}/raw/`)) {
      pictures.push(path.slice(`${repo}/raw/`.length));
      const name = path.includes(fixtureBase()) ? 'git-repos.png' : 'git-settings.png';
      return route.fulfill({ contentType: 'image/png', path: `${import.meta.dir}/../../../handbook/docs/img/${name}` });
    }
    const answer = answers[`${request.method()} ${path}`];
    return answer === undefined ? json(route, 404, { message: `no stand-in for ${path}` }) : json(route, 200, answer(request));
  });
}
