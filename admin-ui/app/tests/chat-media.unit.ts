/* What chat downloads and keeps (src/chat/limited-body.ts,
 * src/chat/media-cache.ts): never more than the limit whatever a sender
 * says, and no blob: URL for ever once nobody shows it.
 *
 *   bun tests/chat-media.unit.ts
 */

import assert from './assert.ts';

const { readAtMost, TooBig } = await import('../src/chat/limited-body.ts');
const { MediaCache, Unshown } = await import('../src/chat/media-cache.ts');

// A body that never ends and names no length is let go at the limit.
let sent = 0;
let stopped = false;
const endless = new ReadableStream<Uint8Array>({
  pull(controller) {
    sent += 1000;
    controller.enqueue(new Uint8Array(1000));
  },
  cancel() {
    stopped = true;
  },
});
const refused = await readAtMost(new Response(endless), 10_000).catch((error: unknown) => error);
assert.ok(refused instanceof TooBig);
assert.ok(stopped && sent < 20_000, `${sent} bytes came`);
const named = new Response('x', { headers: { 'Content-Length': '10001' } });
assert.ok((await readAtMost(named, 10_000).catch((error: unknown) => error)) instanceof TooBig);
assert.equal(new TextDecoder().decode(await readAtMost(new Response('hello'), 5)), 'hello');

// URLs: shared while shown, kept a while after, then revoked oldest first.
const live = new Set<string>();
URL.createObjectURL = (() => {
  const url = `blob:${crypto.randomUUID()}`;
  live.add(url);
  return url;
}) as typeof URL.createObjectURL;
URL.revokeObjectURL = (url) => void live.delete(url);

const cache = new MediaCache();
let loads = 0;
const third = new Blob([new Uint8Array(Math.ceil(Unshown.MaxBytes / 3) + 1)]);
const load = async (): Promise<Blob> => {
  loads += 1;
  return third;
};
const one = cache.hold('one', load);
const again = cache.hold('one', load);
assert.equal(await one.url, await again.url);
assert.equal(loads, 1);
const rest = ['two', 'three', 'four'].map((key) => cache.hold(key, load));
await Promise.all(rest.map((held) => held.url));
one.release();
one.release();
rest[0]?.release();
rest[1]?.release();
assert.equal(live.size, 4, 'two unshown ones fit');
rest[2]?.release();
assert.equal(live.size, 3);
assert.ok(live.has(await one.url), 'still shown by its other holder');
assert.ok(!live.has((await rest[0]?.url) ?? ''), 'the oldest went');
const back = cache.hold('two', load);
assert.ok(live.has(await back.url), 'fetched again when it is shown again');
assert.equal(loads, 5);

// Left while it was still on its way, and one that failed is asked again.
const huge = cache.hold('huge', async () => new Blob([new Uint8Array(Unshown.MaxBytes + 1)]));
huge.release();
assert.ok(!live.has(await huge.url));
await cache.hold('bad', () => Promise.reject(new Error('no'))).url.catch(() => undefined);
await Bun.sleep(0);
assert.ok(live.has(await cache.hold('bad', load).url));

console.log('chat media: ok');
