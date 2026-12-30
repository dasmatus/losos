/* The admin page's server and a browser for the tracker checks, and
 * open(): a tracker page with its API at /repos/api/v1/tracker/ stood in
 * by page.route. Every page fails on a CSP violation or an uncaught
 * error. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { apply, detail, matches, model, now, states } from './tracker-model.ts';
import type { Issue, Model, Pin } from './tracker-types.ts';

declare global {
  interface Window {
    __violations: string[];
    __owned?: unknown;
  }
}

export const { origin, close: closeServer } = await serve({ csp: true });
export const browser = await launch();
export const { check, finish } = runner();

export const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface OpenOptions {
  permission?: string;
  locale?: string;
  viewport?: { width: number; height: number };
  pins?: Pin[] | null;
  /** A box with no tracker project yet, and so no issues. */
  empty?: boolean;
  /** Without losos-mdx: text boxes draw plain text and mention chips. */
  plain?: boolean;
}

export async function open(
  path: string,
  {
    permission = 'admin',
    locale = 'en-US',
    viewport = { width: 1280, height: 900 },
    pins = null,
    empty = false,
    plain = false,
  }: OpenOptions = {},
): Promise<{ page: Page; m: Model; settle: () => Promise<void> }> {
  const m = model(permission);
  m.pins = pins === null ? null : [...pins];
  m.puts = [];
  const like = m.issues[2]!;
  if (empty) m.issues = [];
  const page = await browser.newPage({ viewport, locale });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(e.violatedDirective));
  });
  if (plain) await page.context().route('**/losos_mdx*.wasm', (route) => route.abort());
  await page.route('**/api/profiles', (route) =>
    json(route, 200, {
      people: [
        { name: 'eva', displayName: 'Eva', pronouns: '', about: '', accent: 'rose', accentChosen: true, picture: null, banner: null },
        { name: 'notshared', displayName: 'Matus', pronouns: '', about: '', accent: 'teal', accentChosen: true, picture: null, banner: null },
      ],
    }),
  );
  // An administrator signed in through LosOS Login, whose sidebar pins the
  // box keeps (GET/PUT /api/pins); without `pins` the page has neither.
  if (m.pins !== null) {
    await page.route('**/api/me', (route) => json(route, 200, { name: 'notshared', admin: true, sections: [], shared: [] }));
    await page.route('**/api/pins', (route) => {
      if (route.request().method() === 'PUT') {
        m.pins = route.request().postDataJSON().pins;
        m.puts.push(m.pins!);
      }
      return json(route, 200, { pins: m.pins, limit: 24 });
    });
  }
  const api = '/repos/api/v1';
  await page.route(`**${api}/**`, (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname.slice(api.length);
    const method = req.method();
    const body = method === 'GET' ? null : (req.postDataJSON?.() ?? null);
    if (method !== 'GET') m.calls.push({ method, path: p, body });
    if (p === '/user')
      return json(route, 200, { id: 1, login: 'notshared', full_name: 'Matus', email: '', is_admin: true, is_bot: false });
    if (p === '/user/repos') return json(route, 200, []);
    if (p === '/tracker')
      return json(route, 200, {
        me: 'notshared',
        projects: empty && !m.calls.some((c) => c.path === '/tracker/projects') ? [] : [m.project],
        views: [],
        unread: 1,
        assigned: m.issues.filter((i) => i.assignee === 'notshared').length,
        people: [
          { login: 'notshared', fullName: 'Matus' },
          { login: 'eva', fullName: 'Eva' },
        ],
        ai: false,
        today: '2026-10-22',
      });
    if (p === '/tracker/issues' && method === 'GET')
      return json(route, 200, { issues: m.issues.filter((i) => matches(i, url.searchParams)) });
    if (p === '/tracker/issues' && method === 'POST') {
      const n = m.next++;
      const i: Issue = { ...like, id: n, number: n, key: `BT-${n}`, title: body.title, body: body.body ?? '', assignee: null, labels: [], state: states()[1]!, url: `/repos/issues/BT-${n}` };
      m.issues.push(i);
      return json(route, 201, detail(m, i));
    }
    const one = p.match(/^\/tracker\/issues\/(BT-\d+)$/);
    if (one) {
      const i = m.issues.find((x) => x.key === one[1]);
      if (!i) return json(route, 404, { message: 'no such issue' });
      if (method === 'PATCH') apply(m, i, body);
      return json(route, 200, detail(m, i));
    }
    if (p === '/tracker/projects/BT') return json(route, 200, m.project);
    if (p === '/tracker/projects' && method === 'POST') return json(route, 201, m.project);
    if (p === '/tracker/inbox')
      return json(route, 200, {
        unread: 1,
        items: [{ id: 1, ticketId: 3, kind: 'assigned', actor: 'eva', detail: {}, created: now(), read: false, issue: m.issues[0] }],
      });
    if (p === '/tracker/inbox/read') return json(route, 200, { unread: 0 });
    return json(route, 404, { message: `no stand-in for ${method} ${p}` });
  });
  await page.goto(`${origin}/repos${path}`);
  await page.waitForLoadState('networkidle');
  /* The toast stacks' own <style> at load is refused and harmless (see
   * tests/repos.browser.ts). Nothing after that may add a violation. */
  const atLoad = await page.evaluate(() => window.__violations);
  assert.deepEqual(atLoad, [], `CSP violations at load: ${JSON.stringify(atLoad)}`);
  const settle = async () => {
    const violations = (await page.evaluate(() => window.__violations)).slice(atLoad.length);
    assert.deepEqual(violations, [], `CSP violations: ${violations.join(', ')}`);
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
  };
  return { page, m, settle };
}
