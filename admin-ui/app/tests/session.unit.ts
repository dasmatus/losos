/* A page asks LosOS Login who is here before it asks a GraphQL API that
 * would refuse a stranger with a 401 (src/lib/session.ts).
 *
 *   bun tests/session.unit.ts */

import assert from './assert.ts';

const asked: string[] = [];
let answer = (_path: string): Response => new Response('', { status: 404 });
globalThis.fetch = Object.assign(async (address: RequestInfo | URL) => {
  const { pathname } = new URL(String(address), 'https://box.test');
  asked.push(pathname);
  return answer(pathname);
}, globalThis.fetch);
const page = {
  isSecureContext: true,
  location: { href: 'https://box.test/', host: 'box.test', protocol: 'https:' },
  localStorage: { getItem: () => null, removeItem: () => {} },
  sessionStorage: { getItem: () => null, removeItem: () => {} },
};
Object.assign(globalThis, { window: page });

const { mayBeSomeone, Session, sessionHere } = await import('../src/lib/session.ts');
const { loadMe } = await import('../src/lib/api.ts');
const { officeFiles } = await import('../src/graph/folder/folder.ts');
const { callsReady } = await import('../src/calls/ready.ts');

const named = (username: string) => () => Response.json({ status: 'OK', data: { username, authentication_level: 0 } });

// Nobody: LosOS Login says so, and no GraphQL API is asked.
answer = named('');
assert.equal(await loadMe(), null);
assert.equal(await callsReady(), false);
const refused = await officeFiles({ quiet: true }).catch((error: unknown) => error);
assert.equal((refused as { status?: number }).status, 401);
assert.deepEqual([...new Set(asked)], ['/auth/api/state']);

// While LosOS Login starts nobody is let in, and it is asked again after.
answer = () => new Response('', { status: 502 });
assert.equal(await sessionHere(), Session.Starting);
answer = named('matus');
assert.equal(await mayBeSomeone(), true);

// Someone: the APIs are asked.
asked.length = 0;
answer = (path) => (path === '/calls/api/graphql' ? Response.json({ data: { calls: { ready: true } } }) : named('matus')());
assert.equal(await callsReady(), true);
assert.deepEqual(asked, ['/calls/api/graphql']);

// A box with no LosOS Login answers with the page: ask the API as before.
answer = () => new Response('<!doctype html>');
assert.equal(await sessionHere(), Session.Unsaid);
assert.equal(await mayBeSomeone(), true);

// Plain http carries no session, but a box out of reach still throws.
page.isSecureContext = false;
asked.length = 0;
assert.equal(await sessionHere(), Session.Nobody);
assert.deepEqual(asked, ['/api/health']);
answer = () => {
  throw new TypeError('Failed to fetch');
};
await assert.rejects(sessionHere());
console.log('session: ok');
