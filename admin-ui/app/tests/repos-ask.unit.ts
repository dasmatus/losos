/* The browser checks' GraphQL bridge refuses variables the server
 * refuses, and the tracker's filter fits its schema: a limit is a number,
 * a list is text with commas between. */

import { trackerHome } from '../src/graph/repos/tracker.ts';
import { noteSession, Session } from '../src/lib/session.ts';
import { boardFilter } from '../src/mdx/tracker-embed.ts';
import { keepChatToken, whenSignedOut } from '../src/repos/ask.ts';
import { type Filter, tracker } from '../src/repos/tracker/api.ts';
import assert from './assert.ts';
import { bridgeFetch } from './graph-bridge.ts';

interface Seen {
  url: URL;
  token: string | null;
}

/** The routes behind the bridge: every one answers with nothing in it. */
class Routes {
  static readonly #seen: Seen[] = [];
  static #status = 200;

  static answerWith(status: number): void {
    Routes.#status = status;
  }

  static count(): number {
    return Routes.#seen.length;
  }

  static async answer(input: RequestInfo | URL, init?: RequestInit): Promise<Response> {
    const url = new URL(String(input), 'http://box.test');
    Routes.#seen.push({ url, token: new Headers(init?.headers).get('Authorization') });
    return Response.json({ issues: [] }, { status: Routes.#status });
  }

  static last(): Seen {
    const seen = Routes.#seen.at(-1);
    assert.ok(seen !== undefined, 'no route was called');
    return seen;
  }
}

const kept = new Map<string, string>();
const localStorage = { getItem: (key: string) => kept.get(key) ?? null, setItem: (key: string, value: string) => kept.set(key, value) };
Object.assign(globalThis, { window: { localStorage }, location: { href: 'http://box.test/' } });
await bridgeFetch(Routes.answer as typeof fetch);

// Refused as the server does, before any route is called.
const query = 'query trackerIssues($limit: Int) { trackerIssues(limit: $limit) { issues { id } } }';
const wrong = JSON.stringify({ query, variables: { limit: '50' } });
await assert.rejects(fetch('/repos/api/graphql', { method: 'POST', body: wrong }), /wants Int for trackerIssues\.limit/);
assert.equal(Routes.count(), 0);

await tracker.issues(boardFilter({ project: 'LOS,HW', state: 'closed', limit: '20' }));
assert.equal(Routes.last().url.search, '?project=LOS%2CHW&category=done%2Ccanceled&limit=20');
await tracker.issues({ state: [3, 4], label: [], q: '', due: null, limit: 5 } as unknown as Filter);
assert.equal(Routes.last().url.search, '?state=3%2C4&limit=5');

// The chat token of a person of another box goes along, but never with a
// call for the person signed in here, whose 401 is not the shell's either.
noteSession(Session.Someone);
let told = 0;
whenSignedOut(() => told++);
keepChatToken('abc');
Routes.answerWith(401);
await assert.rejects(trackerHome({ sessionOnly: true }));
assert.deepEqual([Routes.last().token, told], [null, 0]);
await assert.rejects(trackerHome());
assert.deepEqual([Routes.last().token, told], ['token abc', 1]);

// Nobody signed in: only what a visitor may read is asked.
noteSession(Session.Nobody);
const asked = Routes.count();
await assert.rejects(trackerHome({ sessionOnly: true }), /signed out/);
assert.equal(Routes.count(), asked);
await assert.rejects(trackerHome({ sessionOnly: true, visitors: true }));
assert.equal(Routes.count(), asked + 1);
console.log('repos ask: ok');
