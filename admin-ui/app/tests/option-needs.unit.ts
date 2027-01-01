/* The chain of options one option needs (screens/settings/needs.ts): the
 * nearest one that is off in the draft is the one a greyed row names. */
import assert from './assert.ts';
import { firstOff, needsText } from '../src/screens/settings/needs.ts';

type Form = Parameters<typeof firstOff>[0];

class Box {
  private static readonly t3code = { name: 't3code.enable', needs: 'vms.host' };

  static asked() {
    return Box.t3code;
  }

  static form(sharing: boolean, extra: Record<string, string> = {}, more: object[] = []): Form {
    const options = [
      { ...Box.t3code, current: false },
      { name: 'vms.host', needs: 'sharingMyStorage', current: true },
      { name: 'sharingMyStorage', editor: { kind: 'bool' }, current: false },
      ...more,
    ];
    return { draft: { sharingMyStorage: sharing }, extra, options: { options } } as unknown as Form;
  }
}

assert.equal(firstOff(Box.form(true), Box.asked()), null, 'every option it needs is on');
assert.equal(firstOff(Box.form(false), Box.asked()), 'sharingMyStorage', 'an option further up the chain is off');
assert.equal(firstOff(Box.form(true, { 'vms.host': 'false' }), Box.asked()), 'vms.host', 'the draft turned the next one off');
assert.equal(firstOff(Box.form(false, { 'vms.host': 'false' }), Box.asked()), 'vms.host', 'both are off: the nearest is named');
assert.equal(firstOff(Box.form(false), { name: 'plain' }), null, 'an option that needs nothing');
assert.equal(firstOff(Box.form(false), { name: 'old', needs: 'gone.enable' }), null, 'an option the box does not have');
const loop = [{ name: 'a', needs: 'b', current: true }, { name: 'b', needs: 'a', current: true }];
assert.equal(firstOff(Box.form(true, {}, loop), { name: 'a', needs: 'b' }), null, 'two that need each other');

/* One that needs a value: a key that is empty holds it back like a switch that is off. */
const gifs = { name: 'chat.gifs.giphy.enable', needs: 'chat.gifs.giphy.key' };
const key = (current: string, set: string | null = null) => [{ name: gifs.needs, editor: { kind: 'str' }, default: '', current, set }];
assert.equal(firstOff(Box.form(true, {}, key('')), gifs), gifs.needs, 'no key');
assert.equal(firstOff(Box.form(true, { [gifs.needs]: '" "' }, key('')), gifs), gifs.needs, 'a blank key');
assert.equal(firstOff(Box.form(true, { [gifs.needs]: '"abc"' }, key('')), gifs), null, 'a key in the draft');
assert.equal(firstOff(Box.form(true, {}, key('abc')), gifs), null, 'a key the box runs with');
assert.equal(firstOff(Box.form(true, {}, key('abc', '"abc"')), gifs), gifs.needs, 'a key the draft took away');
assert.equal(needsText(Box.form(true, {}, key('')), gifs.needs), 'advanced.needsValue', 'the sentence for a value');
assert.equal(needsText(Box.form(true), 'sharingMyStorage'), 'advanced.needs', 'the sentence for a switch');
console.log('ok');
