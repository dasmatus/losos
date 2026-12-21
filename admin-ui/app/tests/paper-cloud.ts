/* LosOS Cloud stubbed for LosOS Office's browser checks
 * (paper.browser.ts, office-figures.browser.ts): one person's files, the
 * documents they open by id, and a live-editing room per document. Every
 * HTTP route is a page.route() stub; the room is tests/yroom.ts. */

import type { Browser, BrowserContext, Page, Route } from 'playwright';
import { routeWebSocket } from './harness.ts';
import { yroom } from './yroom.ts';

declare global {
  interface Window {
    __violations: string[];
    __ran?: string | number;
  }
}


export type Room = ReturnType<typeof yroom>;

export const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

export interface Entry {
  id: number;
  path: string;
  name: string;
  dir: boolean;
  size: number;
  mtime: number;
  etag: string;
  mime: string;
  favorite: boolean;
}

/** A packed `.paperx` is a tar.xz; the plain kinds are MDX text. */
export function mimeOf(name: string): string {
  const kind = /\.(paper|slides|tmplt)(x?)$/.exec(name);
  const [base, packed] = kind ? [kind[1], kind[2]] : ['paper', ''];
  return packed ? `application/vnd.losos.${base}+tar+xz` : `text/vnd.losos.${base}`;
}

export const entry = (id: number, path: string, mime = 'text/vnd.losos.paper'): Entry => ({
  id,
  path,
  name: path.split('/').pop()!,
  dir: false,
  size: 1,
  mtime: 1,
  etag: 'x',
  mime,
  favorite: false,
});

export interface Made {
  path: string;
  ifNew: string | null;
  pack: string | null;
  body: string | null;
  entry: Entry;
}

/** The stubbed Cloud for a browser serving the app at `origin`. */
export function paperCloud(browser: Browser, origin: string) {
  /* Every room a check opened, closed once at the end: a room's awareness
   * keeps a timer, and one left open (a check that failed before its own
   * room.close(), or one that never called it) keeps the process alive. */
  const rooms = new Set<Room>();
  /* LosOS Cloud for one person, with a folder holding `taken` names already
   * and `files` listed. Every PUT is kept in `made`, with its body. A room
   * named in `room` answers the live-editing socket. */
  async function openCloud(
    path: string,
    {
      files = [],
      taken = [],
      byId = {},
      room = null,
      login = 'matus',
      name = 'Matus',
      perm = 'edit',
      templates = {},
      routes,
    }: {
      files?: Entry[];
      taken?: string[];
      byId?: Record<string, Entry>;
      room?: Room | null;
      login?: string;
      name?: string;
      perm?: string;
      /** A template's text by its id, for GET /office/template/{id}. */
      templates?: Record<string, string>;
      /** More stubs on the context, before the page loads. */
      routes?: (context: BrowserContext) => Promise<void>;
    } = {},
  ): Promise<{ page: Page; context: BrowserContext; errors: string[]; made: Made[] }> {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US', colorScheme: 'light' });
    const errors: string[] = [];
    // Every tab of the context, the ones an opener opens included.
    context.on('page', (p) => {
      p.on('pageerror', (e) => errors.push(String(e)));
      p.on('dialog', (d) => {
        errors.push(`dialog: ${d.message()}`);
        void d.dismiss();
      });
    });
    const page = await context.newPage();
    const made: Made[] = [];
    let next = 500;
    await context.route('**/cloud/api/**', async (route) => {
      const req = route.request();
      const url = new URL(req.url());
      const p = url.pathname.slice('/cloud/api'.length);
      if (p === '/me') return json(route, 200, { login, name, email: '', used: 1e9, free: 9e9, product: 'LosOS Cloud' });
      if (p === '/files') return json(route, 200, { folder: { ...entry(1, ''), dir: true }, entries: files });
      if (p === '/files/content' && req.method() === 'PUT') {
        const at = url.searchParams.get('path') ?? '';
        if (taken.includes(at)) return json(route, 409, { code: 'exists', error: 'exists' });
        const e = entry(next++, at, mimeOf(at));
        made.push({ path: at, ifNew: url.searchParams.get('ifNew'), pack: url.searchParams.get('pack'), body: req.postData(), entry: e });
        byId[e.id] = e;
        return json(route, 201, e);
      }
      const m = /^\/files\/by-id\/(\d+)$/.exec(p);
      if (m) {
        const id = Number(m[1]);
        return byId[id] ? json(route, 200, byId[id]) : json(route, 404, { code: 'notFound', error: 'no' });
      }
      if (p === '/collab/doc') {
        const id = url.searchParams.get('file');
        return json(route, 200, {
          name: byId[id ?? '']?.name ?? 'x',
          owner: 'matus',
          box: 'mattbox.local',
          perm,
          remote: false,
          me: { name, address: `${login}@mattbox.local` },
        });
      }
      const tm = /^\/office\/template\/(\d+)$/.exec(p);
      if (tm) {
        const text = templates[tm[1]!];
        return text === undefined ? json(route, 404, { error: 'notFound' }) : route.fulfill({ status: 200, contentType: 'text/plain', body: text });
      }
      if (p === '/office/open') return json(route, 500, { error: 'no embedded editor' });
      return json(route, 200, {});
    });
    if (routes !== undefined) await routes(context);
    if (room !== null) await routeWebSocket(context as unknown as Page, /\/cloud\/api\/collab\/ws/, (ws) => room.connect(ws, login));
    await context.addInitScript(() => {
      window.__violations = [];
      document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
    });
    await page.goto(origin + path);
    return { page, context, errors, made };
  }

  /** Opens `name` from a room holding `source`, and waits until the page is
   * live and drawn. */
  async function openPaper(
    name: string,
    source: string,
    extra: { room?: Room; login?: string; name?: string; files?: Entry[]; templates?: Record<string, string>; routes?: (context: BrowserContext) => Promise<void> } = {},
  ) {
    const room = extra.room ?? yroom(source);
    rooms.add(room);
    const byId: Record<string, Entry> = { 77: entry(77, name, mimeOf(name)) };
    const opened = await openCloud('/cloud/office/77', { byId, room, ...extra });
    await opened.page.locator('[data-paper-office]').waitFor();
    await opened.page.locator('[data-testid=paper-editor][data-ready]').waitFor();
    await opened.page.locator('[data-testid=office-saved][data-connection=live]').waitFor();
    return { ...opened, room };
  }

  function closeRooms() {
    for (const room of rooms) room.close();
  }

  return { openCloud, openPaper, closeRooms };
}
