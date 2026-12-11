import assert from './assert.ts';

const superDuper = await import('../src/chat/super-duper-secure.tsx');

const {
  flagRoom,
  flaggedKey,
  markFlagged,
  parseSuperDuperHash,
  parseSuperDuperRoute,
  readFlagged,
  readSwitched,
  setSwitched,
  superDuperConversationHash,
  superDuperJoinHash,
  superDuperJoinUrl,
  switchedKey,
} = superDuper;

class MemoryStorage implements superDuper.SuperDuperStorage {
  values = new Map<string, string>();
  getItem(key: string): string | null {
    return this.values.get(key) ?? null;
  }
  setItem(key: string, value: string): void {
    this.values.set(key, value);
  }
  removeItem(key: string): void {
    this.values.delete(key);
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
assert.deepEqual(parseSuperDuperRoute(superDuperConversationHash({ kind: 'contact', id: 7 })), { type: 'conversation', kind: 'contact', id: 7 });
assert.deepEqual(parseSuperDuperRoute(superDuperConversationHash({ kind: 'group', id: 9 })), { type: 'conversation', kind: 'group', id: 9 });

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

const room = '!room:mattbox.local';
const storage = new MemoryStorage();
assert.equal(readFlagged(room, storage), null);
assert.equal(readSwitched(room, storage), null);
flagRoom(room, 'tax', storage);
assert.equal(readFlagged(room, storage), 'tax');
assert.equal(storage.getItem(flaggedKey(room)), 'tax');
assert.equal(readFlagged(room, storage), 'tax');
markFlagged(room, 'legal', storage);
assert.equal(readFlagged(room, storage), 'tax');

const switchedRef = { kind: 'contact', id: 42 } as const;
setSwitched(room, switchedRef, storage);
assert.equal(readFlagged(room, storage), null);
assert.deepEqual(readSwitched(room, storage), switchedRef);
assert.equal(storage.getItem(switchedKey(room)), JSON.stringify(switchedRef));
assert.equal(storage.getItem(flaggedKey(room)), null);

setSwitched(room, { kind: 'group', id: 43 }, storage);
assert.deepEqual(readSwitched(room, storage), { kind: 'group', id: 43 });

flagRoom(room, 'health', storage);
assert.equal(readFlagged(room, storage), null);

const persisted = new MemoryStorage();
flagRoom('!other:mattbox.local', 'credentials', persisted);
assert.equal(readFlagged('!other:mattbox.local', persisted), 'credentials');
assert.equal(persisted.getItem(flaggedKey('!other:mattbox.local')), 'credentials');

for (const name of Object.keys(superDuper)) {
  assert.equal(/dismiss/i.test(name), false, `dismissal export: ${name}`);
}
assert.equal('dismiss' in superDuper, false);
assert.equal('dismissFlagged' in superDuper, false);
assert.equal('clearFlagged' in superDuper, false);

console.log('super-duper-secure: ok');
