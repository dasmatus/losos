/* A page that only looks whether this box has calls or LosOS Repos asks
 * with a GET: nginx refuses a POST where no service answers, and the
 * browser would write that to its console on every page.
 *
 *   bun tests/graph-reading.unit.ts */

import { callsReady } from '../src/calls/ready.ts';
import { startCall } from '../src/graph/sfu/calls.ts';
import { trackerHome } from '../src/graph/repos/tracker.ts';
import { GitError } from '../src/repos/ask.ts';
import assert from './assert.ts';

const sent: { method: string; path: string; asked: string | null }[] = [];
let answer = (): Response => new Response('<!doctype html>', { headers: { 'Content-Type': 'text/html' } });
globalThis.fetch = Object.assign(async (address: RequestInfo | URL, init?: RequestInit) => {
  const { pathname, searchParams } = new URL(String(address), 'http://box.test');
  sent.push({ method: init?.method ?? 'GET', path: pathname, asked: searchParams.get('query') });
  return answer();
}, globalThis.fetch);
Object.assign(globalThis, { window: { localStorage: { getItem: () => null } } });

// The admin page answers where the service is not there.
assert.equal(await callsReady(), false, 'a box without calls has none');
assert.equal(sent.at(-1)?.method, 'GET');
assert.equal(sent.at(-1)?.path, '/calls/api/graphql');
assert.ok(sent.at(-1)?.asked?.includes('ready'));

const missing = await trackerHome({ sessionOnly: true }).catch((error: unknown) => error);
assert.ok(missing instanceof GitError && missing.status === 404, 'a box without LosOS Repos says so');
assert.equal(sent.at(-1)?.method, 'GET');

// The pages of LosOS Repos, and everything that changes something, post.
answer = () => Response.json({ data: { trackerHome: {}, startCall: { call: 'c', created: true }, calls: { ready: true } } });
await trackerHome({});
assert.equal(sent.at(-1)?.method, 'POST');
await startCall({ input: { room: '!a:box' } as Parameters<typeof startCall>[0]['input'] });
assert.equal(sent.at(-1)?.method, 'POST');
assert.equal(await callsReady(), true);
console.log('graph-reading: ok');
