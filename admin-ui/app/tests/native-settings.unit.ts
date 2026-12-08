/* The Liquid Glass level in force (src/native/settings.ts glassLevel):
 * Reduce Transparency on Apple means no blur; following the system is the
 * system default, 50; an on-device override is the slider's value.
 *
 *   bun tests/native-settings.unit.ts
 */

import assert from './assert.ts';

const { glassLevel, glassOptics } = await import('../src/native/settings.ts');

let passed = 0;
const check = (name: string, fn: () => void) => {
  fn();
  passed++;
  console.log(`  ok   ${name}`);
};

const system = { glass: 80, glassOverride: false };
const override = { glass: 80, glassOverride: true };

check('Apple, following the system: the system default, 50', () => {
  assert.equal(glassLevel(system, { apple: true, reduceTransparency: false }), 50);
});
check('Apple, the on-device override: the slider', () => {
  assert.equal(glassLevel(override, { apple: true, reduceTransparency: false }), 80);
});
check('Apple, Reduce Transparency: no blur, even with an override', () => {
  assert.equal(glassLevel(override, { apple: true, reduceTransparency: true }), 0);
  assert.equal(glassLevel(system, { apple: true, reduceTransparency: true }), 0);
});
check('off Apple: the saved slider, as before, and Reduce Transparency ignored', () => {
  assert.equal(glassLevel(override, { apple: false, reduceTransparency: false }), 80);
  assert.equal(glassLevel(override, { apple: false, reduceTransparency: true }), 80);
});
check('0 is clear glass, 100 is 24 px of blur', () => {
  assert.deepEqual(glassOptics(0), { blur: 0, variant: 'clear' });
  assert.deepEqual(glassOptics(100), { blur: 24, variant: 'frosted' });
});

console.log(`${passed} passed`);
