/* A stand-in for /api/store/* in browser checks: the box's shapes, answered
 * from store-fixtures.ts, so a check can prove what the page asked for. */

import type { Page, Route } from 'playwright';
import type { StoreInstallRequest, StoreInstalled, StoreItem, StoreList, StoreShare, StoreShareRequest } from '../src/store/types.ts';
import { storeInstalled, storeItems } from './store-fixtures.ts';

export interface StoreStub {
  /** Every request, as `GET /api/store/mcps?again=1`. */
  hits: string[];
  /** Every install the page sent. */
  sent: StoreInstallRequest[];
}

export interface StubOptions {
  /** Changes one list's answer; `asked` counts that list's requests from 1. */
  list?: (path: string, answer: StoreList, asked: number) => StoreList | null;
  /** Refuses an install with this answer. */
  refuse?: { status: number; body: unknown };
  installed?: StoreInstalled[];
}

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/** The skill the box finds in a repository the person added. */
const added = (source: string): StoreItem => ({
  id: `skill-added-${source}`,
  kind: 'skill',
  name: 'house-style',
  summary: 'Write the way this team writes.',
  source,
  publisher: source.split('/')[0] ?? source,
  installRef: `git+https://github.com/${source}.git`,
});

const config = (id: string): StoreItem => ({
  id,
  kind: 'config',
  name: id.split(':').at(-1) ?? id,
  summary: 'A configuration from this box.',
  source: 'This box',
  publisher: 'LosOS',
  installRef: id,
});

class FakeStore {
  readonly #stub: StoreStub = { hits: [], sent: [] };
  get stub() { return this.#stub; }
  readonly #asked = new Map<string, number>();
  readonly #shares = new Map<string, StoreShare>();
  #installed: StoreInstalled[];
  #made = 0;

  readonly #options: StubOptions;
  get options() { return this.#options; }
  constructor(options: StubOptions) {
    this.#options = options;
    this.#installed = options.installed ?? storeInstalled();
  }

  answer(route: Route): Promise<void> {
    const request = route.request();
    const url = new URL(request.url());
    const path = url.pathname.replace('/api/store/', '');
    this.#stub.hits.push(`${request.method()} ${url.pathname}${url.search}`);
    const id = decodeURIComponent(path.split('/').at(-1) ?? '');
    switch (`${request.method()} ${path.split('/')[0] ?? ''}`) {
      case 'GET mcps':
      case 'GET services':
      case 'GET skills':
      case 'GET templates':
        return this.#list(route, path, url.searchParams.get('sources') ?? '');
      case 'GET installed':
        return json(route, 200, { items: this.#installed, total: this.#installed.length });
      case 'DELETE installed':
        this.#installed = this.#installed.filter((entry) => entry.id !== id);
        return json(route, 200, { id, deleted: true });
      case 'POST install':
        return this.#install(route, request.postDataJSON() as StoreInstallRequest);
      case 'GET shares':
        return json(route, 200, { shares: [...this.#shares.values()].reverse(), total: this.#shares.size });
      case 'POST share':
        return this.#share(route, request.postDataJSON() as StoreShareRequest);
      case 'GET share':
        return this.#shares.has(id) ? json(route, 200, this.#shares.get(id)) : json(route, 404, { error: `no such share: ${id}` });
      case 'DELETE share':
        return json(route, 200, { deleted: this.#shares.delete(id) });
      default:
        return json(route, 404, { error: `no stub for ${request.method()} ${path}` });
    }
  }

  #list(route: Route, path: string, sources: string): Promise<void> {
    const asked = (this.#asked.get(path) ?? 0) + 1;
    this.#asked.set(path, asked);
    const items = storeItems().filter((item) => `${item.kind}s` === path);
    if (path === 'skills') items.push(...sources.split(',').filter(Boolean).map(added));
    const answer: StoreList = {
      items,
      total: items.length,
      ...(path === 'services' ? { runAs: ['notshared', 'shared'] } : {}),
    };
    const given = this.#options.list === undefined ? answer : this.#options.list(path, answer, asked);
    return given === null ? json(route, 502, { error: 'the box is starting' }) : json(route, 200, given);
  }

  #install(route: Route, body: StoreInstallRequest): Promise<void> {
    this.#stub.sent.push(body);
    if (this.#options.refuse !== undefined) return json(route, this.#options.refuse.status, this.#options.refuse.body);
    const item = storeItems().find((entry) => entry.id === body.itemId);
    if (item === undefined) return json(route, 400, { error: `no such store item: ${body.itemId}` });
    const { itemId, target, assistantSlug, runAs } = body;
    const { kind, name, source, publisher, installRef } = item;
    const record = { id: `made-${++this.#made}`, itemId, target, assistantSlug, runAs, kind, name, source, publisher, installRef, installedAt: new Date().toISOString() };
    this.#installed = [...this.#installed, record as StoreInstalled];
    return json(route, 200, record);
  }

  #share(route: Route, body: StoreShareRequest): Promise<void> {
    const token = `share-${++this.#made}`;
    const link = body.mode === 'link';
    const share: StoreShare = {
      token,
      mode: body.mode,
      item: config(body.itemId),
      url: link ? `/api/store/share/${token}#sig` : null,
      repoUrl: link ? null : (body.repoUrl ?? null),
      signature: link ? 'sig' : null,
      createdAt: new Date().toISOString(),
      expiresAt: body.expiresAt ?? null,
    };
    this.#shares.set(token, share);
    return json(route, 200, share);
  }
}

/** Call after any catch-all route, so these win. */
export async function stubStoreApi(page: Page, options: StubOptions = {}): Promise<StoreStub> {
  const store = new FakeStore(options);
  await page.route('**/api/store/**', (route) => store.answer(route));
  return store.stub;
}
