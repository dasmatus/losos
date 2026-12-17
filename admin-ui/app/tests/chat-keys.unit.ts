/* Sealing the chat's recovery key with a passkey's PRF bytes
 * (src/chat/keys/seal.ts), without a browser: the round trip, and that a
 * wrong passkey, another person, another host or a changed byte opens
 * nothing.
 *
 *   bun tests/chat-keys.unit.ts
 */

import assert from './assert.ts';

const { Base64Url, KeySeal, SealError } = await import('../src/chat/keys/seal.ts');

let passed = 0;
async function test(name: string, fn: () => void | Promise<void>) {
  await fn();
  passed++;
  console.log(`ok ${name}`);
}

const fill = (n: number, f: (i: number) => number) => Uint8Array.from({ length: n }, (_, i) => f(i));
const key = fill(32, (i) => i * 7);
const prf = fill(32, (i) => 255 - i);
const salt = fill(32, (i) => i);
const me = '@eva:box.local';
const cred = Base64Url.encode(fill(20, (i) => i + 1));

async function refused(work: Promise<unknown>) {
  let caught: unknown = null;
  await work.catch((e: unknown) => {
    caught = e;
  });
  assert.ok(caught instanceof SealError, `expected a SealError, got ${String(caught)}`);
}

await test('base64url round-trips every byte and has no padding', () => {
  const all = fill(256, (i) => i);
  const text = Base64Url.encode(all);
  assert.ok(/^[A-Za-z0-9_-]+$/.test(text));
  assert.deepEqual([...(Base64Url.decode(text) ?? [])], [...all]);
  assert.equal(Base64Url.decode('not base64!'), null);
});

await test('a seal has the shape the box checks', async () => {
  const seal = await KeySeal.wrap(key, prf, salt, me, 'box.local', cred);
  assert.equal(seal.version, 1);
  assert.equal(seal.rpId, 'box.local');
  assert.equal(seal.salt.length, 43);
  assert.equal(seal.iv.length, 16);
  assert.equal(Base64Url.decode(seal.ciphertext)?.length, 48);
});

await test('the same passkey opens it again', async () => {
  const seal = await KeySeal.wrap(key, prf, salt, me, 'box.local', cred);
  assert.deepEqual([...(await KeySeal.unwrap(seal, prf, me))], [...key]);
});

await test('the ciphertext never holds the key', async () => {
  const seal = await KeySeal.wrap(key, prf, salt, me, 'box.local', cred);
  const sealed = Base64Url.decode(seal.ciphertext) ?? new Uint8Array();
  assert.notDeepEqual([...sealed.subarray(0, 32)], [...key]);
});

await test('another passkey, person, host or passkey ID opens nothing', async () => {
  const seal = await KeySeal.wrap(key, prf, salt, me, 'box.local', cred);
  await refused(KeySeal.unwrap(seal, fill(32, () => 1), me));
  await refused(KeySeal.unwrap(seal, prf, '@adam:box.local'));
  await refused(KeySeal.unwrap({ ...seal, rpId: 'other.local' }, prf, me));
  await refused(KeySeal.unwrap({ ...seal, credentialId: Base64Url.encode(fill(20, () => 9)) }, prf, me));
});

await test('a changed byte anywhere is refused', async () => {
  const seal = await KeySeal.wrap(key, prf, salt, me, 'box.local', cred);
  const flip = (text: string) => {
    const bytes = Base64Url.decode(text) ?? new Uint8Array();
    bytes[0] = (bytes[0] ?? 0) ^ 1;
    return Base64Url.encode(bytes);
  };
  await refused(KeySeal.unwrap({ ...seal, ciphertext: flip(seal.ciphertext) }, prf, me));
  await refused(KeySeal.unwrap({ ...seal, iv: flip(seal.iv) }, prf, me));
  await refused(KeySeal.unwrap({ ...seal, salt: flip(seal.salt) }, prf, me));
});

await test('two seals of one key differ', async () => {
  const a = await KeySeal.wrap(key, prf, salt, me, 'box.local', cred);
  const b = await KeySeal.wrap(key, prf, salt, me, 'box.local', cred);
  assert.notEqual(a.iv, b.iv);
  assert.notEqual(a.ciphertext, b.ciphertext);
});

console.log(`${passed} passed`);
