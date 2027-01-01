import assert from './assert.ts';

const storageModule = await import('../src/chat/secure/storage.ts');
const route = await import('../src/chat/secure/route.ts');

const { Held } = await import('../src/chat/secure/held.ts');
const { readSwitched, setSwitched, switchedKey } = storageModule;
const { parseSuperDuperHash, superDuperConversationHash, superDuperJoinHash, superDuperJoinUrl } = route;

class MemoryStorage implements storageModule.SuperDuperStorage {
  #values = new Map<string, string>();
  get values() { return this.#values; }
  getItem(key: string): string | null {
    return this.#values.get(key) ?? null;
  }
  setItem(key: string, value: string): void {
    this.#values.set(key, value);
  }
  removeItem(key: string): void {
    this.#values.delete(key);
  }
  key(index: number): string | null {
    return [...this.#values.keys()][index] ?? null;
  }
  get length(): number {
    return this.#values.size;
  }
}

assert.equal(parseSuperDuperHash(''), null);
assert.equal(parseSuperDuperHash('#/room/!x:mattbox.local'), null);
assert.equal(parseSuperDuperHash('#/super-duper-secure/room/1'), null);
assert.equal(parseSuperDuperHash('#/super-duper-secure/contact/nope'), null);
assert.equal(parseSuperDuperHash('#/super-duper-secure/contact/-1'), null);
assert.equal(parseSuperDuperHash('#/super-duper-secure/contact/1/extra'), null);

assert.deepEqual(parseSuperDuperHash('#/super-duper-secure/contact/12'), { type: 'conversation', kind: 'contact', id: 12 });
assert.deepEqual(parseSuperDuperHash('#/super-duper-secure/group/34'), { type: 'conversation', kind: 'group', id: 34 });
assert.deepEqual(parseSuperDuperHash(superDuperConversationHash({ kind: 'contact', id: 7 })), { type: 'conversation', kind: 'contact', id: 7 });
assert.deepEqual(parseSuperDuperHash(superDuperConversationHash({ kind: 'group', id: 9 })), { type: 'conversation', kind: 'group', id: 9 });

const invitation = 'https://smp.example/i#abc?x=1&y=a b';
const encoded = encodeURIComponent(invitation);
assert.equal(superDuperJoinHash(invitation), `#/super-duper-secure/join?link=${encoded}`);
assert.equal(superDuperJoinUrl(invitation), `/chat/#/super-duper-secure/join?link=${encoded}`);
assert.deepEqual(parseSuperDuperHash(`#/super-duper-secure/join?link=${encoded}`), { type: 'join', link: invitation });
assert.deepEqual(parseSuperDuperHash('#/super-duper-secure/join'), { type: 'join', link: '' });
assert.deepEqual(parseSuperDuperHash(`#/super-duper-secure/join?link=${encodeURIComponent('simplex:/invitation#x&y=z')}`), {
  type: 'join',
  link: 'simplex:/invitation#x&y=z',
});

const room = '@matus:mattbox.local|!room:mattbox.local';
const storage = new MemoryStorage();
assert.equal(readSwitched(room, storage), null);

// The message box holds Send only while the text that did it is there.
assert.equal(Held.ground(room, storage), null);
Held.draft(room, 'credentials');
assert.deepEqual(Held.ground(room, storage), { category: 'credentials', event: null });
Held.draft(room, null);
assert.equal(Held.ground(room, storage), null, 'reworded');
Held.draft(room, 'credentials');
Held.emptied(room);
assert.equal(Held.ground(room, storage), null, 'deleted');
assert.equal(storage.length, 0, 'nothing of a draft is kept');

// "This isn't confidential" covers this text until the box is empty.
Held.draft(room, 'tax');
Held.release(room, { category: 'tax', event: null }, storage);
Held.draft(room, 'tax');
assert.equal(Held.ground(room, storage), null);
Held.emptied(room);
Held.draft(room, 'tax');
assert.equal(Held.ground(room, storage)?.category, 'tax', 'the next text is checked again');
Held.emptied(room);

// A received message holds until a person releases it, also after a reload.
Held.message(room, '$one', 'tax', storage);
Held.message(room, '$two', 'health', storage);
assert.deepEqual(Held.ground(room, storage), { category: 'tax', event: '$one' });
assert.equal(Held.ground('@eva:mattbox.local|!room:mattbox.local', storage), null);
Held.release(room, { category: 'tax', event: '$one' }, storage);
assert.deepEqual(Held.ground(room, storage), { category: 'health', event: '$two' });
Held.message(room, '$one', 'tax', storage);
assert.deepEqual(Held.ground(room, storage), { category: 'health', event: '$two' }, 'released for good');
Held.drop(room, '$two', storage);
assert.equal(Held.ground(room, storage), null, 'deleted by its sender');
Held.message(room, '$three', 'tax', storage);

const switchedRef = { kind: 'contact', id: 42 } as const;
setSwitched(room, switchedRef, storage);
Held.moved(room, storage);
assert.equal(Held.ground(room, storage), null);
assert.deepEqual(readSwitched(room, storage), switchedRef);
assert.equal(storage.getItem(switchedKey(room)), JSON.stringify(switchedRef));

setSwitched(room, { kind: 'group', id: 43 }, storage);
assert.deepEqual(readSwitched(room, storage), { kind: 'group', id: 43 });

// Another person on the same browser sees none of it.
assert.equal(readSwitched('@eva:mattbox.local|!room:mattbox.local', storage), null);
const old = new MemoryStorage();
old.setItem('losos.sssm.switched.!room:mattbox.local', '{"kind":"group","id":1}');
old.setItem('losos.sdsmm.flagged.@matus:mattbox.local|!room:mattbox.local', 'credentials');
old.setItem('unrelated', 'kept');
storageModule.forgetOld(old);
assert.deepEqual([...old.values.keys()], ['unrelated']);

console.log('super-duper-secure: ok');
