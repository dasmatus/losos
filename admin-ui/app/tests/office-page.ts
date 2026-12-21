/* LosOS Cloud's Office and Notes in a browser with their routes stubbed,
 * and the box's AI answering what a check hands it: shared by the checks
 * of the bar over a selection and of Ask AI. */

import type { Browser, Page, Route } from 'playwright';

declare global {
  interface Window {
    __violations: string[];
  }
}

export const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const entry = (id: number, path: string, mime = 'text/markdown') => ({ id, path, name: path.split('/').pop()!, dir: false, size: 1, mtime: 1, etag: 'x', mime, favorite: false });

const notes: Record<string, string> = {
  'Garden.md': '# Garden\n\nThe beds face south.\n\n## Watering\n\nWater the tomatoes every morning before nine.\n',
  'Tomatoes.md': '# Tomatoes\n\nSan Marzano and Black Krim.\n',
};

function vault() {
  return {
    root: 'Notes',
    name: 'Notes',
    folderId: 7,
    notes: Object.entries(notes).map(([path, text], i) => ({ id: 100 + i, path, size: text.length, mtime: 1, etag: 'e1', title: null, aliases: [], tags: [], links: [], private: false })),
    canvases: [],
    files: [],
    folders: [],
  };
}

/** LosOS Cloud with the stubs Office and Notes need, and the box's AI. */
export interface AskPayload {
  sources?: { text?: string; title?: string }[];
}

/** What the box's AI answers: each poll of the ask gets the next state. */
export type AskStates = Record<string, unknown>[];

/** `assistant`: AI is on; `ready`: the box's model answers (as `assistant`
 *  unless named). */
export interface AskOptions {
  assistant?: boolean;
  ready?: boolean;
  answers?: AskStates;
}

export async function openCloud(
  browser: Browser,
  origin: string,
  path: string,
  { assistant = false, ready = assistant, answers }: AskOptions = {},
) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US', colorScheme: 'light' });
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  const asked: AskPayload[] = [];
  await page.route('**/cloud/api/**', async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname.slice('/cloud/api'.length);
    if (p === '/me') return json(route, 200, { login: 'matus', name: 'Matus', email: '', used: 1e9, free: 9e9, product: 'LosOS Cloud' });
    if (p === '/files') return json(route, 200, { folder: { ...entry(1, ''), dir: true }, entries: [] });
    if (p === '/files/by-id/77') return json(route, 200, entry(77, 'Notes/Plan.md'));
    if (p === '/collab/doc') {
      return json(route, 200, { name: 'Plan.md', owner: 'matus', box: 'mattbox.local', perm: 'edit', remote: false, me: { name: 'Matus', address: 'matus@mattbox.local' } });
    }
    if (p === '/notes/root') return json(route, 200, { root: 'Notes' });
    if (p === '/notes/vault') return json(route, 200, vault());
    if (p === '/files/content') {
      const rel = (url.searchParams.get('path') ?? '').replace(/^Notes\//, '');
      const text = notes[rel];
      if (text === undefined) return json(route, 404, { code: 'notFound', error: 'no such file' });
      return route.fulfill({ status: 200, contentType: 'text/markdown', headers: { etag: '"e1"' }, body: text });
    }
    if (p === '/office/open') return json(route, 500, { error: 'no embedded editor' });
    return json(route, 200, {});
  });
  // The AI switch is off unless a check wants Ask AI.
  await page.route('**/api/ai', (route) => json(route, 200, assistant ? {} : { disable: true }));
  await page.route('**/api/assistant', (route) => json(route, 200, ready ? { available: true, ready: true, model: 'stand-in' } : { available: false }));
  const states = answers ?? [{ id: 'a1', state: 'done', answer: 'Water the plants daily.', cut: false }];
  let polled = 0;
  await page.route('**/api/assistant/asks', (route) => {
    asked.push(JSON.parse(route.request().postData() ?? '{}'));
    return json(route, 200, states[0]);
  });
  await page.route('**/api/assistant/asks/*', (route) => {
    polled = Math.min(polled + 1, states.length - 1);
    return json(route, 200, states[polled]);
  });
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  await page.goto(origin + path);
  return { page, context, errors, asked };
}

export async function openDoc(browser: Browser, origin: string, options: AskOptions = {}) {
  const opened = await openCloud(browser, origin, '/cloud/office/77', options);
  await opened.page.locator('[data-markdown-office]').waitFor();
  await opened.page.locator('.cm-content').waitFor();
  return opened;
}

export async function type(page: Page, value: string): Promise<void> {
  await page.locator('.cm-content').click();
  await page.keyboard.press('Control+A');
  await page.keyboard.press('Delete');
  await page.keyboard.insertText(value);
}

/** Picks the last `n` characters with the keyboard. */
export async function pickLast(page: Page, n: number): Promise<void> {
  await page.keyboard.press('End');
  for (let i = 0; i < n; i++) await page.keyboard.press('Shift+ArrowLeft');
}
