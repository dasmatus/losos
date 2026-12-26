/* Which texts the code editor takes from the page (src/components/editor/
 * echoes.ts): one it told the page itself, handed back late, is not written
 * over what was typed since; one from outside is.
 *
 *   bun tests/editor-echoes.unit.ts
 */

import assert from './assert.ts';
import { Echoes } from '../src/components/editor/echoes.ts';

const typed = new Echoes();
for (const text of ['a', 'ab', 'abc']) typed.tell(text);
assert.ok(typed.hears('ab'), 'a text handed back late counted as one from outside');
assert.ok(typed.hears('abc'), 'the last text counted as one from outside');
assert.ok(!typed.hears('ab'), 'an old text set again from outside was ignored');

const built = new Echoes();
built.tell('half');
assert.ok(!built.hears('a finished build'), 'a text from outside was ignored');
assert.ok(!built.hears('half'), 'a text from before the outside one was kept');

console.log('ok');
