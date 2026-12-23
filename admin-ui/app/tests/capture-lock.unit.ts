/* What a page that shares the screen leaves for the others to find
 * (src/lib/presenting.ts holdCapture, src/lib/capture-lock.ts): the lock,
 * from the share's start to its end, and a beat once the lock is there.
 *
 *   bun tests/capture-lock.unit.ts
 */

import assert from './assert.ts';

const held = new Set<string>();
const locks = {
  request: async (name: string, _options: LockOptions, run: () => Promise<void>): Promise<void> => {
    await Bun.sleep(5);
    held.add(name);
    await run();
    held.delete(name);
  },
  query: async () => ({ held: [...held].map((name) => ({ name })) }),
};
Object.assign(globalThis, { window: globalThis, isSecureContext: true });
Object.defineProperty(globalThis, 'navigator', { value: { locks } });

const { CaptureLock } = await import('../src/lib/capture-lock.ts');
const { holdCapture } = await import('../src/lib/presenting.ts');

const track = new EventTarget() as MediaStreamTrack;
let beats = 0;
const listener = new BroadcastChannel('losos-capture');
listener.onmessage = () => {
  beats += 1;
};

assert.equal(await CaptureLock.held(), false);
const release = holdCapture(track);
await Bun.sleep(50);
assert.equal(await CaptureLock.held(), true);
assert.equal(beats, 2, 'one at the start, one when the lock is there');
release();
await Bun.sleep(5);
assert.equal(await CaptureLock.held(), false);

// The browser's own "Stop sharing", before the lock was even granted.
holdCapture(track);
track.dispatchEvent(new Event('ended'));
await Bun.sleep(50);
assert.equal(await CaptureLock.held(), false);
listener.close();

console.log('capture lock: ok');
