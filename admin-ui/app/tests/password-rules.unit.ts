/* The box's own password rules as the pages evaluate them
 * (src/lib/password-rules/), on the cases lososd's tests run too
 * (backend/password-rules.json), and the ready-made rules.
 *
 *   bun tests/password-rules.unit.ts */

import assert from './assert.ts';
import { keeps } from '../src/lib/password-rules/check.ts';
import { emptyDraft, ruleOf } from '../src/lib/password-rules/draft.ts';
import { presets } from '../src/lib/password-rules/presets.ts';
import type { Check } from '../src/lib/password-rules/types.ts';

// The nix check hands the file over by path: it lives outside this package.
const file = Bun.env.LOSOS_PASSWORD_RULE_CASES ?? `${import.meta.dir}/../../../backend/password-rules.json`;
const shared = await Bun.file(file).json();

for (const { check, password, name, now, met } of shared.cases) {
  assert.equal(keeps(check as Check, password, { name, now }), met, `${JSON.stringify(check)} on ${password}`);
}

// A pattern only lososd can read is left to lososd.
const setting = { name: 'eva', now: 1766430000 };
assert.equal(keeps({ kind: 'pattern', regex: '(?i)salmon' + '(?P<n>x)' }, 'salmon', setting), null, 'a Rust-only pattern');

// The ready-made rules differ from one another, and one password can keep
// a good handful of the game's.
assert.equal(new Set(presets.map((preset) => JSON.stringify(preset.rule.check))).size, presets.length);
const password = 'may🥚2024Shell-VxVII-He-9🐛🐛🐛8';
const broken = presets
  .filter((preset) => ['digits-25', 'month', 'roman', 'sponsor', 'roman-35', 'element', 'leap-year', 'egg', 'caterpillars', 'no-name'].includes(preset.id))
  .filter((preset) => keeps(preset.rule.check, password, setting) !== true);
assert.deepEqual(broken.map((preset) => preset.id), []);

// The form makes a rule only once it has what its kind needs.
assert.equal(ruleOf(emptyDraft), null);
assert.equal(ruleOf({ ...emptyDraft, number: '129' }), null);
assert.deepEqual(ruleOf({ ...emptyDraft, number: '16' }), { check: { kind: 'length', min: 16 } });
assert.equal(ruleOf({ ...emptyDraft, kind: 'avoids', words: ' , ' }), null);
assert.deepEqual(ruleOf({ ...emptyDraft, kind: 'contains', words: 'Pepsi, Shell,', number: '1', label: ' Thank a sponsor ' }), {
  label: 'Thank a sponsor',
  check: { kind: 'contains', any: ['Pepsi', 'Shell'], times: 1 },
});
console.log(`password rules: ${shared.cases.length} shared cases ok`);
