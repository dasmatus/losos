/* A drag in Diagrams selects no text. WebKit reads only the prefixed
 * -webkit-user-select and Bun's bundler does not add it, so each rule in the
 * bundled stylesheets has to carry both names with one value. */

import { Glob } from 'bun';
import assert from './assert.ts';
import { runner } from './harness.ts';

const { check, finish } = runner();
const styles = `${import.meta.dir}/../src/lab/styles`;

await check('every user-select in Diagrams is bundled with the name WebKit reads', async () => {
  const entrypoints = await Array.fromAsync(new Glob('*.css').scan({ cwd: styles, absolute: true }));
  const built = await Bun.build({ entrypoints, minify: true });
  const css = (await Promise.all(built.outputs.map((file) => file.text()))).join('\n');
  const values = (name: RegExp) => [...css.matchAll(name)].map((found) => found[1]);
  const plain = values(/[{;]user-select:(\w+)/g);
  assert.ok(plain.length > 0, 'the canvas turns text selection off');
  assert.deepStrictEqual(values(/-webkit-user-select:(\w+)/g), plain);
});

finish();
