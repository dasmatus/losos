/* The box password-rules.browser.ts runs against: the few answers the Users
 * pane and Your account need, and password rules that are kept. */

import type { Browser, BrowserContext, Page, Route } from 'playwright';
import type { Rule } from '../src/lib/password-rules/types.ts';

export interface Box {
  page: Page;
  context: BrowserContext;
  posts: { path: string; body: unknown }[];
}

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface OpenOptions {
  path?: string;
  rules?: Rule[];
  refuse?: string | null;
  viewport?: { width: number; height: number };
  /** While true, reading the rules fails. */
  down?: { now: boolean };
  /** What a save of the rules waits for. */
  held?: Promise<void>;
}

/** Opens a page of the admin UI on a stubbed box that keeps password rules. */
export const opener = (browser: Browser, origin: string) => async ({
  path = '/settings/users',
  rules = [],
  refuse = null,
  viewport = { width: 1280, height: 900 },
  down = { now: false },
  held = Promise.resolve(),
}: OpenOptions = {}): Promise<Box> => {
  const context = await browser.newContext({ viewport, locale: 'en-US' });
  const page = await context.newPage();
  const posts: Box['posts'] = [];
  let kept = rules;
  const eva = { name: 'eva', displayName: 'Eva Novak', email: 'eva@mattbox.home.arpa', groups: ['losos-account'], disabled: false };
  const signIn = { twoFactor: false, passwordDays: 0 };
  const answers: Record<string, unknown> = {
    'setup/claim': { claimed: true },
    me: { name: 'jan', displayName: 'Jan', groups: ['losos-admins'], admin: true, spareKey: false, sections: ['account'], standalone: true, shared: [] },
    state: { mode: 'local', sharing: false },
    settings: { hostName: 'mattbox' },
    status: { state: 'idle', progress: 0, message: '' },
    people: { standalone: true, you: 'jan', sections: ['account'], rules: signIn, roles: [], people: [eva] },
    'profiles/jan': { name: 'jan', displayName: 'Jan', pronouns: '', about: '', accent: 'teal', picture: false, banner: false, blocked: false },
    account: {
      name: 'jan', displayName: 'Jan', email: 'jan@mattbox.home.arpa', factors: { app: false, passkeys: [] },
      passwordSetAt: 1790000000, passwordExpiresAt: null, rules: signIn, locked: [],
    },
  };
  await page.route('**/api/**', async (route) => {
    const asked = new URL(route.request().url()).pathname.replace(/^\/api\//, '');
    if (route.request().method() !== 'POST') {
      if (asked === 'password-rules' && down.now) return json(route, 503, { error: 'starting' });
      return json(route, 200, asked === 'password-rules' ? { rules: kept } : (answers[asked] ?? {}));
    }
    const body = JSON.parse(route.request().postData() ?? '{}');
    posts.push({ path: asked, body });
    if (asked !== 'people/password-rules') return json(route, 200, {});
    if (refuse !== null) return json(route, 400, { error: refuse });
    await held;
    kept = body.rules.rules;
    return json(route, 200, { rules: kept });
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, context, posts };
};
