/* The app-store typed client must use lososd, not invented fixture data. */

import assert from './assert.ts';
import { bridgeFetch } from './graph-bridge.ts';
import { listStoreMcps } from '../src/store/api.ts';

let requested = false;
let requestedPath = '';
let requestedMethod = '';
let requestedAuthorization: string | null = null;

const fetchStub: typeof fetch = (input, init) => {
  requested = true;
  requestedPath = String(input);
  requestedMethod = init?.method ?? 'GET';
  requestedAuthorization = new Headers(init?.headers).get('Authorization');
  return Promise.resolve(
    new Response(JSON.stringify({ items: [], total: 0 }), {
      status: 200,
      headers: { 'Content-Type': 'application/json' },
    }),
  );
};

await bridgeFetch(fetchStub);

const result = await listStoreMcps();

assert.ok(requested, 'GET /api/store/mcps is requested from lososd');
assert.equal(requestedPath, '/api/store/mcps');
assert.equal(requestedMethod, 'GET');
assert.equal(requestedAuthorization, null);
assert.deepEqual(result.items, []);
assert.equal(result.total, 0);
