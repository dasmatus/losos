/* Whose notification history a page keeps (src/lib/notification-center.ts):
 * each person's is their own, what comes in before the page knows who is
 * here goes to them, and nothing stays in memory once they are gone.
 *
 *   bun tests/notification-owner.unit.ts
 */

import assert from './assert.ts';
import { bridgeFetch } from './graph-bridge.ts';

class Shelf {
  readonly #kept = new Map<string, string>();
  get kept() { return this.#kept; }
  #getItem = (key: string): string | null => this.#kept.get(key) ?? null;
  get getItem() { return this.#getItem; }
  #setItem = (key: string, value: string): void => void this.#kept.set(key, value);
  get setItem() { return this.#setItem; }
  #removeItem = (key: string): void => void this.#kept.delete(key);
  get removeItem() { return this.#removeItem; }
}

const local = new Shelf();
let here: string | null = null;
Object.assign(globalThis, {
  window: globalThis,
  localStorage: local,
  sessionStorage: new Shelf(),
  location: { host: 'box.local', href: 'https://box.local/' },
  fetch: async () =>
    here === null
      ? Response.json({ error: 'unauthorized' }, { status: 401 })
      : Response.json({ name: here, displayName: here, groups: [], admin: false, spareKey: false, sections: [] }),
});
await bridgeFetch(fetch);
local.setItem('losos.notificationCentre.v1', JSON.stringify({ dnd: false, entries: [] }));

const { loadMe, saveToken, signOut } = await import('../src/lib/api.ts');
const { getNotificationState, recordNotification } = await import('../src/lib/notification-center.ts');

const titles = () => getNotificationState().entries.map((entry) => entry.title);
const arrive = async (name: string | null) => {
  here = name;
  await loadMe();
};

// Nobody is known yet: it is shown, and written nowhere.
recordNotification({ title: 'early' });
assert.deepEqual(titles(), ['early']);
assert.deepEqual([...local.kept.keys()], ['losos.notificationCentre.v1']);

// Eva is here: the early one is hers, and the list everybody shared is gone.
await arrive('eva');
recordNotification({ title: 'for eva' });
assert.deepEqual(titles(), ['for eva', 'early']);
assert.equal(local.getItem('losos.notificationCentre.v1'), null);

// Signed out in the same page: nothing is left to show, and what still
// comes in is not handed to the next person.
await arrive(null);
assert.deepEqual(titles(), []);
recordNotification({ title: 'after eva' });
await arrive('jan');
assert.deepEqual(titles(), []);
recordNotification({ title: 'for jan' });
assert.deepEqual(titles(), ['for jan']);

// From one person straight to the other, and to the spare key.
await arrive('eva');
assert.deepEqual(titles(), ['for eva', 'early']);
await arrive(null);
saveToken('a'.repeat(64));
assert.deepEqual(titles(), []);
recordNotification({ title: 'for the key' });
signOut();
assert.deepEqual(titles(), []);
await arrive('eva');
assert.deepEqual(titles(), ['for eva', 'early']);

console.log('notification owner: ok');
