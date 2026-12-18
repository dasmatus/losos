/* Presentation mode's text finder (src/lib/private-text.ts) and its keys
 * (src/lib/presenting.ts): what turns into a bar while the screen is seen,
 * and what stays readable.
 *
 *   bun tests/presenting.unit.ts
 */

import assert from './assert.ts';

const { presentingSpans } = await import('../src/lib/private-text.ts');
const { isPresentingShortcut, presentingKeys } = await import('../src/lib/presenting.ts');

const hidden = (text: string) => presentingSpans(text).map((s) => text.slice(s.start, s.end));

// What a stranger watching must not read.
assert.deepEqual(hidden('write to eva.novak@example.sk today'), ['eva.novak@example.sk']);
assert.deepEqual(hidden('call +421 905 123 456 after six'), ['+421 905 123 456']);
assert.deepEqual(hidden('(555) 123-4567'), ['555) 123-4567']);
assert.deepEqual(hidden('pay 0x52908400098527886E0F7030069857D2E4169EE7 please'), ['0x52908400098527886E0F7030069857D2E4169EE7']);
assert.deepEqual(hidden('sol 7EcDhSYGxXyscszYEp35KHN8vvw3svAuLKTzXwCFLtV'), ['7EcDhSYGxXyscszYEp35KHN8vvw3svAuLKTzXwCFLtV']);
assert.deepEqual(hidden('btc bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq'), ['bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq']);
assert.deepEqual(hidden('token losos_pat_8fJ2kLm9QxZ7aB3cD4eF5gH6iJ7kL8mN'), ['losos_pat_8fJ2kLm9QxZ7aB3cD4eF5gH6iJ7kL8mN']);
// lib/sensitive.ts's checked details are bars here too.
assert.deepEqual(hidden('card 4242 4242 4242 4242, IBAN GB82 WEST 1234 5698 7654 32'), [
  '4242 4242 4242 4242',
  'GB82 WEST 1234 5698 7654 32',
]);
// Two finds that touch become one bar.
assert.equal(presentingSpans('a@b.co+421905123456').length, 1);

// What stays readable.
assert.deepEqual(hidden('see you on 15.12.2026 or 2026-12-15 at 12:30'), []);
assert.deepEqual(hidden('internationalization, counterrevolutionaries'), []);
assert.deepEqual(hidden('room 1234, order 5678'), []);
assert.deepEqual(hidden('commit 9f3c2e1a and branch fix-42'), []);

// Alt+Shift+H on the physical key, never with Ctrl or Cmd.
const key = (init: Partial<KeyboardEvent>) => ({ altKey: false, shiftKey: false, ctrlKey: false, metaKey: false, code: '', ...init }) as KeyboardEvent;
assert.ok(isPresentingShortcut(key({ altKey: true, shiftKey: true, code: 'KeyH' })));
assert.ok(!isPresentingShortcut(key({ altKey: true, code: 'KeyH' })));
assert.ok(!isPresentingShortcut(key({ altKey: true, shiftKey: true, ctrlKey: true, code: 'KeyH' })));
assert.deepEqual(presentingKeys(true), ['⌥', '⇧', 'H']);
assert.deepEqual(presentingKeys(false), ['Alt', 'Shift', 'H']);

console.log('presentation mode unit checks passed');
