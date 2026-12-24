/* The browser checks' GraphQL bridge refuses the variables the server
 * refuses, and the tracker's filter fits its schema: a limit is a number,
 * a list is text with commas between. */

import type { BrowserContext } from 'playwright';
import { readFile } from '../scripts/graph/schema.ts';
import { trackerHome } from '../src/graph/repos/tracker.ts';
import { boardFilter } from '../src/mdx/tracker-embed.ts';
import { keepChatToken, whenSignedOut } from '../src/repos/ask.ts';
import { type Filter, tracker } from '../src/repos/tracker/api.ts';
import assert from './assert.ts';
import { bridgeGraphs } from './graph-bridge.ts';
import { takesOf } from './graph-variables.ts';

interface Seen {
  url: URL;
  token: string | null;
}

/** The routes behind the bridge: every one answers with nothing in it. */
class Routes {
  static readonly seen: Seen[] = [];
  static status = 200;

  static async answer(input: RequestInfo | URL, init?: RequestInit): Promise<Response> {
    const url = new URL(String(input), 'http://box.test');
    Routes.seen.push({ url, token: new Headers(init?.headers).get('Authorization') });
    return Response.json({ issues: [] }, { status: Routes.status });
  }

  static last(): Seen {
    const seen = Routes.seen.at(-1);
    assert.ok(seen !== undefined, 'no route was called');
    return seen;
  }
}

const kept = new Map<string, string>();
const localStorage = { getItem: (key: string) => kept.get(key) ?? null, setItem: (key: string, value: string) => kept.set(key, value) };
Object.assign(globalThis, { window: { fetch: Routes.answer, localStorage }, location: { href: 'http://box.test/' } });
// The bridge's page half, run here in place of a page.
await bridgeGraphs({ addInitScript: async (script: (given: unknown) => void, given: unknown) => script(given) } as unknown as BrowserContext);
globalThis.fetch = window.fetch;

const takes = takesOf([
  readFile(
    'kinds',
    `extend type Query {
      find(limit: Int, size: Float, on: Boolean, words: String, id: ID, any: JSON, key: String!): Int @route(is: "GET /api/find")
    }
    extend type Mutation {
      save(input: Change!): Int @route(is: "POST /api/save")
    }
    input Change { name: String! ids: [Int!] inside: Change }`,
  ),
]);

function misfit(name: string, variables: Record<string, unknown>): string | null {
  const given = Object.fromEntries(Object.keys(takes.fields[name] ?? {}).map((arg) => [arg, arg]));
  return window.graphMisfit(takes, [{ name, given }], variables);
}

const fitting = { limit: 5, size: 1.5, on: false, words: '', id: 7, any: { a: [1] }, key: 'LOS' };
assert.equal(misfit('find', fitting), null);
assert.equal(misfit('find', { limit: null, size: 2, id: 'seven', key: 'LOS' }), null);
for (const [arg, value] of [['limit', '5'], ['limit', 1.5], ['size', '1'], ['on', 'true'], ['words', 5], ['id', 1.5], ['id', true], ['key', null]] as const) {
  assert.ok(misfit('find', { ...fitting, [arg]: value })?.startsWith(`Invalid value for argument "${arg}", expected type`), `${arg}: ${String(value)}`);
}
assert.ok(misfit('find', { limit: 5 })?.includes('"key" of type "String!" is required'));
assert.equal(misfit('save', { input: { name: 'a', ids: [1, 2], inside: { name: 'b', ids: null } } }), null);
assert.equal(misfit('save', { input: { name: 'a', ids: 1 } }), null, 'one value is a list of one');
assert.ok(misfit('save', { input: { name: 'a', ids: [1, '2'] } })?.includes('"input.ids.1", expected type "Int"'));
assert.ok(misfit('save', { input: { name: 'a', ids: [null] } })?.includes('"input.ids.0"'));
assert.ok(misfit('save', { input: { name: 'a', inside: {} } })?.includes('"input.inside", field "name"'));
assert.ok(misfit('save', { input: { name: 'a', nmae: 'b' } })?.includes('unknown field "nmae" of type "Change"'));
assert.ok(misfit('save', { input: 'a' })?.includes('expected type "Change"'));
assert.ok(misfit('save', {})?.includes('is required but not provided'));
assert.ok(window.graphMisfit(takes, [{ name: 'save', given: { input: 'input', at: 'at' } }], {})?.includes('Unknown argument "at"'));

// A whole request: refused as the server does, before any route is called.
const query = 'query trackerIssues($limit: Int) { trackerIssues(limit: $limit) { issues { id } } }';
const refused = await fetch('/repos/api/graphql', { method: 'POST', body: JSON.stringify({ query, variables: { limit: '50' } }) });
assert.equal(refused.status, 200);
assert.deepEqual(await refused.json(), { data: null, errors: [{ message: 'Invalid value for argument "limit", expected type "Int"' }] });
assert.equal(Routes.seen.length, 0);

await tracker.issues(boardFilter({ project: 'LOS,HW', state: 'closed', limit: '20' }));
assert.equal(Routes.last().url.search, '?project=LOS%2CHW&category=done%2Ccanceled&limit=20');
await tracker.issues({ state: [3, 4], label: [], q: '', due: null, limit: 5 } as unknown as Filter);
assert.equal(Routes.last().url.search, '?state=3%2C4&limit=5');

// The chat token of a person of another box goes along, but never with a
// call for the person signed in here, whose 401 is not the shell's either.
let told = 0;
whenSignedOut(() => told++);
keepChatToken('abc');
Routes.status = 401;
await assert.rejects(trackerHome({ sessionOnly: true }));
assert.deepEqual([Routes.last().token, told], [null, 0]);
await assert.rejects(trackerHome());
assert.deepEqual([Routes.last().token, told], ['token abc', 1]);
console.log('graph variables: ok');
