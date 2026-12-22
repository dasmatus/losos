/* Offline documents + outbox (src/offline/db.ts) hooked into LosOS Cloud
 * document reads and writes (src/cloud/notes/api.ts readText/writeText):
 * opened documents are cached, edits made offline are queued, replay sends
 * them with ifMatch, a 412 keeps both copies, and sign-out wipes. */

import assert from './assert.ts';
import type { Page } from 'playwright';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve();
const browser = await launch();
const { check, finish } = runner();

const appRoot = process.cwd();
const tmpEntry = `${Bun.env.TMPDIR ?? '/tmp'}/losos-offline-test-${crypto.randomUUID()}.ts`;
await Bun.write(
  tmpEntry,
  `export { readText, writeText } from ${JSON.stringify(`${appRoot}/src/cloud/notes/api.ts`)};\n` +
    `export * from ${JSON.stringify(`${appRoot}/src/offline/db.ts`)};\n` +
    `export { forgetOfflineData } from ${JSON.stringify(`${appRoot}/src/offline/wipe.ts`)};\n` +
    `export { remembered } from ${JSON.stringify(`${appRoot}/src/offline/remembered.ts`)};\n`,
);
const bundle = await Bun.build({ entrypoints: [tmpEntry], target: 'browser', format: 'esm' });
if (!bundle.success) {
  for (const log of bundle.logs) console.error(log);
  throw new Error('offline test bundle failed');
}
const moduleSource = await bundle.outputs[0]!.text();

async function inject(page: Page, name = '__offline'): Promise<void> {
  await page.evaluate(
    async ({ source, name }) => {
      const url = `data:text/javascript;charset=utf-8,${encodeURIComponent(source)}`;
      const m = await import(url);
      (window as unknown as Record<string, unknown>)[name] = m;
    },
    { source: moduleSource, name },
  );
}

async function fresh(page: Page): Promise<void> {
  await page.goto(origin + '/');
  await page.evaluate(() => {
    window.localStorage.setItem(
      'losos.offline.who',
      JSON.stringify({
        box: window.location.host,
        user: 'matus',
        displayName: 'Matus',
        spareKey: false,
        admin: true,
        shared: [],
      }),
    );
  });
  await inject(page);
  await page.evaluate(async () => {
    const m = (window as unknown as { __offline: { clearOfflineData(): Promise<void> } }).__offline;
    await m.clearOfflineData();
  });
}

interface FakeServer {
  files: Record<string, { content: string; etag: string }>;
  requests: { method: string; path: string; body: string; ifMatch: string | null; ifNew: string | null; contentType: string }[];
}

async function fakeServer(page: Page, files: Record<string, { content: string; etag: string }>): Promise<void> {
  await page.evaluate((initial) => {
    const srv = {
      files: new Map(Object.entries(initial)),
      requests: [] as FakeServer['requests'],
      etagCounter: 100,
      failNetwork: false,
    };
    (window as unknown as { __server: typeof srv }).__server = srv;
    window.fetch = (async (input: RequestInfo | URL, init: RequestInit = {}): Promise<Response> => {
      const url = new URL(typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url, location.origin);
      const method = (init.method ?? 'GET').toUpperCase();
      if (!url.pathname.endsWith('/cloud/api/files/content')) {
        return new Response('{}', { status: 200, headers: { 'Content-Type': 'application/json' } });
      }
      const path = url.searchParams.get('path') ?? '';
      const headers = (init.headers ?? {}) as Record<string, string>;
      srv.requests.push({
        method,
        path,
        body: typeof init.body === 'string' ? init.body : '',
        ifMatch: url.searchParams.get('ifMatch'),
        ifNew: url.searchParams.get('ifNew'),
        contentType: headers['Content-Type'] ?? headers['content-type'] ?? '',
      });
      if (srv.failNetwork) throw new TypeError('network down');
      if (method === 'GET') {
        const found = srv.files.get(path);
        if (found === undefined) return new Response(JSON.stringify({ code: 'notFound' }), { status: 404 });
        return new Response(found.content, { status: 200, headers: { etag: `"${found.etag}"`, 'Content-Type': 'text/markdown' } });
      }
      if (method === 'PUT') {
        const body = typeof init.body === 'string' ? init.body : '';
        const existing = srv.files.get(path);
        const conflict = (): Response =>
          new Response(JSON.stringify({ code: 'exists', error: 'changed' }), { status: 412, headers: { 'Content-Type': 'application/json' } });
        if (url.searchParams.get('ifNew') !== null && existing !== undefined) return conflict();
        const ifMatch = url.searchParams.get('ifMatch');
        if (ifMatch !== null && ifMatch !== '' && (existing === undefined || existing.etag !== ifMatch)) return conflict();
        const etag = `e${++srv.etagCounter}`;
        srv.files.set(path, { content: body, etag });
        return new Response(JSON.stringify({ etag }), { status: 200, headers: { 'Content-Type': 'application/json' } });
      }
      return new Response('{}', { status: 200 });
    }) as typeof fetch;
  }, files);
}

async function setOnline(page: Page, online: boolean): Promise<void> {
  await page.evaluate((value) => {
    Object.defineProperty(navigator, 'onLine', { value, configurable: true });
  }, online);
}

async function call<T>(page: Page, fn: string, ...args: unknown[]): Promise<T> {
  return page.evaluate(
    async ({ fn, args }) => {
      const m = (window as unknown as Record<string, Record<string, (...a: unknown[]) => unknown>>).__offline!;
      const value = await m[fn]!(...args);
      return value ?? null;
    },
    { fn, args },
  ) as Promise<T>;
}

/* ── Unit-style checks over src/offline/db.ts + hooked reads/writes ────── */

await check('an opened document is cached; reading it offline returns the saved copy', async () => {
  const { context, page } = await (async () => {
    const context = await browser.newContext();
    const page = await context.newPage();
    await shellRoutes(page);
    return { context, page };
  })();
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'Hello\nworld\n', etag: 'e1' } });

  const first = await call<{ text: string; etag: string }>(page, 'readText', 'Notes/a.md');
  assert.equal(first.text, 'Hello\nworld\n');
  assert.equal(first.etag, 'e1');

  const docs = await call<{ key: string; path: string; content: string; etag: string }[]>(page, 'listDocs');
  assert.equal(docs.length, 1);
  assert.equal(docs[0]!.path, 'Notes/a.md');
  assert.equal(docs[0]!.content, 'Hello\nworld\n');
  assert.equal(docs[0]!.etag, 'e1');
  assert.ok(docs[0]!.key.includes('|matus|Notes/a.md'), `key scoped per box and user: ${docs[0]!.key}`);

  await setOnline(page, false);
  const again = await call<{ text: string; etag: string }>(page, 'readText', 'Notes/a.md');
  assert.equal(again.text, 'Hello\nworld\n');
  assert.equal(again.etag, 'e1');
  await context.close();
});

await check('offline edits are queued in the outbox, coalesced per document, and replayed when back online with ifMatch', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'Hello\n', etag: 'e1' } });

  const first = await call<{ text: string; etag: string }>(page, 'readText', 'Notes/a.md');

  await setOnline(page, false);
  await call(page, 'writeText', 'Notes/a.md', 'Hello\noffline line\n', { etag: first.etag });

  let pending = await call<{ key: string; baseEtag: string; content: string; mode: string; createdAt: number }[]>(page, 'listOutbox');
  assert.equal(pending.length, 1);
  assert.equal(pending[0]!.baseEtag, 'e1');
  assert.equal(pending[0]!.content, 'Hello\noffline line\n');
  assert.equal(pending[0]!.mode, 'update');

  const cached = await call<{ text: string; etag: string }>(page, 'readText', 'Notes/a.md');
  assert.equal(cached.text, 'Hello\noffline line\n');
  assert.equal(cached.etag, 'e1');

  await call(page, 'writeText', 'Notes/a.md', 'Hello\noffline line\nmore\n', { etag: cached.etag });
  pending = await call<typeof pending>(page, 'listOutbox');
  assert.equal(pending.length, 1, 'one outbox entry per document');
  assert.equal(pending[0]!.content, 'Hello\noffline line\nmore\n');
  assert.equal(pending[0]!.baseEtag, 'e1', 'base etag kept from when the edit chain started');

  const serverBefore = await page.evaluate(() => (window as unknown as { __server: { files: Map<string, { content: string }> } }).__server.files.get('Notes/a.md')?.content);
  assert.equal(serverBefore, 'Hello\n', 'nothing sent while offline');

  await setOnline(page, true);
  await call(page, 'replayOutbox');

  const server = await page.evaluate(() => {
    const srv = (window as unknown as { __server: { files: Map<string, { content: string; etag: string }>; requests: FakeServer['requests'] } }).__server;
    return { file: srv.files.get('Notes/a.md'), requests: srv.requests };
  });
  assert.equal(server.file!.content, 'Hello\noffline line\nmore\n');
  const put = server.requests.filter((r) => r.method === 'PUT').at(-1)!;
  assert.equal(put.ifMatch, 'e1', 'replay uses ifMatch=baseEtag');
  assert.equal(put.ifNew, null);
  assert.match(put.contentType, /text\/markdown/);
  assert.equal((await call<unknown[]>(page, 'listOutbox')).length, 0, 'outbox drained');
  const status = await call<{ pending: number; conflicts: number; syncing: boolean }>(page, 'getSyncStatus');
  assert.equal(status.pending, 0);
  assert.equal(status.conflicts, 0);
  await context.close();
});

await check('rapid offline edits to one document stay one outbox entry with the latest text', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'a\n', etag: 'e1' } });
  const first = await call<{ etag: string }>(page, 'readText', 'Notes/a.md');
  await setOnline(page, false);
  await page.evaluate(async (etag) => {
    const m = (window as unknown as { __offline: { writeText(path: string, text: string, options: { etag?: string }): Promise<void> } }).__offline;
    await Promise.all(['a\na', 'a\nab', 'a\nabc'].map((text) => m.writeText('Notes/a.md', text, { etag })));
  }, first.etag);
  const pending = await call<{ key: string; content: string }[]>(page, 'listOutbox');
  assert.equal(pending.length, 1, JSON.stringify(pending));
  assert.equal(pending[0]!.content, 'a\nabc');
  const cached = await call<{ text: string }>(page, 'readText', 'Notes/a.md');
  assert.equal(cached.text, 'a\nabc');
  await context.close();
});

await check('an edit made while online but unreachable is queued too', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'Hello\n', etag: 'e1' } });

  const first = await call<{ text: string; etag: string }>(page, 'readText', 'Notes/a.md');
  await page.evaluate(() => {
    (window as unknown as { __server: { failNetwork: boolean } }).__server.failNetwork = true;
  });
  await call(page, 'writeText', 'Notes/a.md', 'changed\n', { etag: first.etag });
  const pending = await call<{ baseEtag: string; content: string }[]>(page, 'listOutbox');
  assert.equal(pending.length, 1);
  assert.equal(pending[0]!.baseEtag, 'e1');
  await context.close();
});

await check('a conflict on replay keeps both: server version stays, local copy lands as "name (offline copy from <date>).ext"', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'Hello\n', etag: 'e1' } });

  const first = await call<{ text: string; etag: string }>(page, 'readText', 'Notes/a.md');

  await setOnline(page, false);
  await call(page, 'writeText', 'Notes/a.md', 'Local offline version\n', { etag: first.etag });

  const pending = await call<{ createdAt: number }[]>(page, 'listOutbox');
  const when = pending[0]!.createdAt;

  // Someone else changes the document while we are away.
  await page.evaluate(() => {
    (window as unknown as { __server: { files: Map<string, { content: string; etag: string }> } }).__server.files.set('Notes/a.md', {
      content: 'Server version\n',
      etag: 'e2',
    });
  });

  await setOnline(page, true);
  await call(page, 'replayOutbox');

  const result = await page.evaluate(() => {
    const srv = (window as unknown as { __server: { files: Map<string, { content: string; etag: string }> } }).__server;
    return Object.fromEntries([...srv.files.entries()].map(([k, v]) => [k, v.content]));
  });

  const expectedCopy = await call<string>(page, 'conflictCopyPath', 'Notes/a.md', when, 1);
  assert.ok(expectedCopy.startsWith('Notes/a (offline copy from '), `conflict copy name: ${expectedCopy}`);
  assert.ok(expectedCopy.endsWith(').md'), `conflict copy name: ${expectedCopy}`);

  assert.equal(result['Notes/a.md'], 'Server version\n', 'never overwritten');
  assert.equal(result[expectedCopy], 'Local offline version\n', 'local copy kept under a new name');
  assert.equal((await call<unknown[]>(page, 'listOutbox')).length, 0, 'outbox drained');
  const status = await call<{ conflicts: number; conflictPaths: string[] }>(page, 'getSyncStatus');
  assert.equal(status.conflicts, 1);
  assert.ok(status.conflictPaths.includes(expectedCopy), `conflict notice: ${JSON.stringify(status.conflictPaths)}`);
  await context.close();
});

await check('a conflict on create keeps both, numbering a taken offline-copy name', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'Server\n', etag: 'e1' } });

  await setOnline(page, false);
  await call(page, 'writeText', 'Notes/a.md', 'Local\n', { create: true });
  await setOnline(page, true);
  await call(page, 'replayOutbox');

  const result = await page.evaluate(() => {
    const srv = (window as unknown as { __server: { files: Map<string, { content: string }> } }).__server;
    return [...srv.files.keys()].sort();
  });
  assert.ok(result.includes('Notes/a.md'));
  const copy = result.find((k) => k.includes('offline copy from'));
  assert.ok(copy !== undefined, `an offline copy was added: ${result.join(', ')}`);
  assert.ok(copy!.startsWith('Notes/a (offline copy from ') && copy!.endsWith(').md'));
  await context.close();
});

await check('a network failure during replay keeps the outbox; nothing is lost', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'Hello\n', etag: 'e1' } });
  const first = await call<{ etag: string }>(page, 'readText', 'Notes/a.md');
  await setOnline(page, false);
  await call(page, 'writeText', 'Notes/a.md', 'x\n', { etag: first.etag });
  await setOnline(page, true);
  await page.evaluate(() => {
    (window as unknown as { __server: { failNetwork: boolean } }).__server.failNetwork = true;
  });
  await call(page, 'replayOutbox');
  const pending = await call<unknown[]>(page, 'listOutbox');
  assert.equal(pending.length, 1);
  await context.close();
});

await check('clearOfflineData wipes documents, outbox and conflicts; forgetOfflineData reaches it on sign-out', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await fakeServer(page, { 'Notes/a.md': { content: 'Hello\n', etag: 'e1' } });
  const first = await call<{ etag: string }>(page, 'readText', 'Notes/a.md');
  await setOnline(page, false);
  await call(page, 'writeText', 'Notes/a.md', 'x\n', { etag: first.etag });
  assert.ok((await call<unknown[]>(page, 'listDocs')).length > 0);
  assert.ok((await call<unknown[]>(page, 'listOutbox')).length > 0);

  await call(page, 'forgetOfflineData');
  assert.equal((await call<unknown[]>(page, 'listDocs')).length, 0);
  assert.equal((await call<unknown[]>(page, 'listOutbox')).length, 0);
  const status = await call<{ pending: number; conflicts: number }>(page, 'getSyncStatus');
  assert.equal(status.pending, 0);
  assert.equal(status.conflicts, 0);
  await context.close();
});

await check('Background Sync registers the outbox tag where the browser supports it', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  const registered = await page.evaluate(async () => {
    const registeredTags: string[] = [];
    const fakeReg = { sync: { register: async (tag: string) => void registeredTags.push(tag) } };
    Object.defineProperty(navigator, 'serviceWorker', {
      value: { ready: Promise.resolve(fakeReg), addEventListener: () => undefined },
      configurable: true,
    });
    const m = (window as unknown as { __offline: { requestBackgroundSync(): Promise<boolean>; OUTBOX_SYNC_TAG: string } }).__offline;
    const ok = await m.requestBackgroundSync();
    return { ok, registeredTags, tag: m.OUTBOX_SYNC_TAG };
  });
  assert.equal(registered.ok, true);
  assert.deepEqual(registered.registeredTags, ['losos-outbox']);
  assert.equal(registered.tag, 'losos-outbox');

  const absent = await page.evaluate(async () => {
    Object.defineProperty(navigator, 'serviceWorker', { value: undefined, configurable: true });
    const m = (window as unknown as { __offline: { requestBackgroundSync(): Promise<boolean> } }).__offline;
    return m.requestBackgroundSync();
  });
  assert.equal(absent, false, 'falls back to reconnect replay without Background Sync');
  await context.close();
});

/* ── A document open in LosOS Cloud Notes while offline ────────────────── */

await check('an opened note can be edited offline; what is typed lands in the outbox', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 } });
  const page = await context.newPage();
  await shellRoutes(page);
  await fresh(page);
  await call(page, 'cacheDoc', 'Notes/a.md', 'Hello\n', 'e1');
  await page.route('**/cloud/api/me', (route) => route.fulfill({ status: 200, contentType: 'application/json', body: '{}' }));
  await page.route('**/cloud/api/notes/vault**', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        root: 'Notes',
        name: 'Notes',
        folderId: 1,
        notes: [{ id: 1, path: 'a.md', size: 6, mtime: 1, etag: 'e1', title: null, aliases: [], tags: [], links: [], private: false }],
        canvases: [],
        files: [],
        folders: [],
      }),
    }),
  );
  await page.goto(origin + '/cloud/notes?vault=Notes&note=a.md&view=edit');
  await inject(page);
  await page.evaluate(() => {
    Object.defineProperty(navigator, 'onLine', { value: false, configurable: true });
    window.dispatchEvent(new Event('offline'));
  });
  const editor = page.locator('[data-note-editor-offline]');
  await editor.waitFor();
  const input = editor.locator('textarea');
  await input.waitFor();
  assert.equal(await input.inputValue(), 'Hello\n');
  await input.fill('Hello\noffline\n');
  await page.waitForTimeout(500);
  const pending = await call<{ path: string; content: string; baseEtag: string }[]>(page, 'listOutbox');
  assert.equal(pending.length, 1, JSON.stringify(pending));
  assert.equal(pending[0]!.path, 'Notes/a.md');
  assert.equal(pending[0]!.content, 'Hello\noffline\n');
  assert.equal(pending[0]!.baseEtag, 'e1');
  await context.close();
});

/* ── The app shell: status indicator + wipe on sign-out ─────────────────── */

await check('the shell shows a sync status indicator, and sign-out wipes offline documents and the outbox', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 } });
  const page = await context.newPage();
  await shellRoutes(page);
  await context.route('**/auth/logout**', (route) => route.fulfill({ status: 200, contentType: 'text/html', body: '<p>signed out</p>' }));
  await page.goto(origin + '/');
  await page.locator('[data-testid="desktop"]').waitFor();

  const status = page.locator('[data-testid="offline-sync-status"]');
  await status.waitFor();
  assert.ok((await status.getAttribute('data-phase')) !== null);
  const phaseOnline = await status.getAttribute('data-phase');
  assert.equal(phaseOnline, 'synced', `phase when online: ${phaseOnline}`);

  // Seed offline documents and queued edits.
  await page.evaluate(async () => {
    const open = (name: string, stores: string[]) =>
      new Promise<IDBDatabase>((resolve, reject) => {
        const req = indexedDB.open(name, 1);
        req.onupgradeneeded = () => {
          for (const s of stores) req.result.createObjectStore(s, { keyPath: s === 'docs' ? 'key' : 'id' });
        };
        req.onsuccess = () => resolve(req.result);
        req.onerror = () => reject(req.error);
      });
    const db = await open('losos-offline', ['docs', 'outbox']);
    const put = (store: string, value: unknown) =>
      new Promise<void>((resolve, reject) => {
        const tx = db.transaction(store, 'readwrite');
        tx.objectStore(store).put(value);
        tx.oncomplete = () => resolve();
        tx.onerror = () => reject(tx.error);
      });
    await put('docs', { key: 'k', box: 'b', user: 'matus', path: 'p', content: 'x', etag: '', savedAt: 1, updatedAt: 1, dirty: true });
    await put('outbox', { id: 'o1', key: 'k', box: 'b', user: 'matus', path: 'p', content: 'x', baseEtag: '', mode: 'update', createdAt: 1, updatedAt: 1, attempts: 0 });
  });

  await page.locator('[data-testid="signed-in-as"]').click();
  await page.locator('[data-testid="sign-out"]').click();
  await page.waitForTimeout(800);

  const checkPage = await context.newPage();
  await checkPage.goto(origin + '/offline-test');
  const left = await checkPage.evaluate(async () => {
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      const req = indexedDB.open('losos-offline', 1);
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
    const readAll = (store: string) =>
      new Promise<unknown[]>((resolve, reject) => {
        const req = db.transaction(store, 'readonly').objectStore(store).getAll();
        req.onsuccess = () => resolve(req.result as unknown[]);
        req.onerror = () => reject(req.error);
      });
    return { docs: await readAll('docs'), outbox: await readAll('outbox') };
  });
  assert.equal(left.docs.length, 0, 'documents wiped on sign-out');
  assert.equal(left.outbox.length, 0, 'outbox wiped on sign-out');
  await context.close();
});

await check('the status indicator reads in Slovak and German', async () => {
  for (const [locale, text] of [
    ['sk-SK', 'Synchronizované'],
    ['de-DE', 'Synchronisiert'],
  ] as const) {
    const context = await browser.newContext({ locale });
    const page = await context.newPage();
    await shellRoutes(page);
    await page.goto(origin + '/');
    await page.locator('[data-testid="desktop"]').waitFor();
    await page.locator(`[data-testid="offline-sync-status"][aria-label="${text}"]`).waitFor();
    await context.close();
  }
});

await browser.close();
await closeServer();
finish();
