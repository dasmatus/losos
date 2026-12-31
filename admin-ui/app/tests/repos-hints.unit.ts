/* The pure half of the hints in changed code: which server reads a file,
 * where the names go in a line, the archive a worker unpacks, and where
 * TypeScript finds a repository's own packages. */

import { readTar, untar } from '../src/language-servers/untar.ts';
import { ScriptFiles } from '../src/language-servers/script-files.ts';
import { parsePatch } from '../src/repos/diff/rows.ts';
import { colourRows } from '../src/repos/diff/colours.ts';
import { withHints } from '../src/repos/hints/place.ts';
import { filesByLanguage } from '../src/repos/hints/use-hints.ts';
import { languageOfCode } from '../src/repos/hints/language.ts';
import assert from './assert.ts';
import { fixtureChange } from './repos-files-fixtures.ts';
import { packed, tarred } from './tarred.ts';

assert.deepEqual(
  ['a/b.rs', 'c.tsx', 'c.mjs', 'd.py', 'e.pyi', 'f.json', 'Cargo.toml', 'rs'].map(languageOfCode),
  ['rust', 'script', 'script', 'python', 'python', null, null, null],
);
const changed = [
  fixtureChange({ filename: 'b.rs', patch: '' }),
  fixtureChange({ filename: 'a.rs', patch: '' }),
  fixtureChange({ filename: 'gone.rs', status: 'deleted', patch: '' }),
  fixtureChange({ filename: 'moved.ts', patch: null }),
];
assert.deepEqual([...filesByLanguage(changed)], [['rust', ['b.rs', 'a.rs']]], 'only files with lines to show, in their order');

// Names go in front of the value, on the new side alone.
const rows = parsePatch(['@@ -1,2 +1,2 @@', '-water("bed", 1);', '+water("bed", 2);', ' stop();'].join('\n'));
const plain = colourRows(rows, 'rust');
const placed = withHints(rows, plain, [[1, 13, 'minutes:'], [1, 6, 'what:'], [9, 0, 'far:']]);
const shown = placed.map((line) => line.map(({ text, hint }) => (hint === true ? `[${text}]` : text)).join(''));
assert.deepEqual(shown.slice(1), ['water("bed", 1);', 'water([what:]"bed", [minutes:]2);', 'stop();']);
const own = placed.map((line) => line.filter(({ hint }) => hint !== true).map(({ text }) => text).join(''));
assert.deepEqual(own, plain.map((line) => line.map(({ text }) => text).join('')), 'the code itself is the same');
assert.ok(placed[2]?.some(({ text, marked }) => text === '2' && marked), 'a changed word stays marked');

// Both ways a tar holds a long path, a folder, and a file of exactly one block.
const long = `${'deep/'.repeat(40)}file.rs`;
const files = { 'short.rs': 'fn a() {}', [long]: 'fn b() {}', 'block.rs': 'x'.repeat(512), 'empty.rs': '' };
const read = readTar(tarred(files));
assert.deepEqual([...read].map(([path, bytes]) => [path, new TextDecoder().decode(bytes)]), Object.entries(files));
assert.deepEqual([...(await untar(packed(files))).keys()], Object.keys(files));

const code = new ScriptFiles(
  new Map([
    ['package.json', '{ "name": "whole" }'],
    ['ui/tsconfig.json', '{}'],
    ['ui/src/a.ts', 'a'],
    ['shared/package.json', '{ "name": "@garden/shared" }'],
    ['shared/index.ts', 'shared'],
    ['broken/package.json', '{'],
  ]),
  new Map([['lib.d.ts', 'library']]),
);
assert.equal(code.read('/code/node_modules/@garden/shared/index.ts'), 'shared');
assert.equal(code.hasFolder('/code/node_modules/@garden/shared'), true);
assert.equal(code.read('/code/node_modules/react/index.ts'), undefined);
assert.equal(code.read(code.libraryName('/x/lib.d.ts')), 'library');
assert.equal(code.configFor('/code/ui/src/a.ts'), '/code/ui/tsconfig.json');
assert.equal(code.configFor('/code/shared/index.ts'), undefined);
assert.deepEqual(code.under('/code/ui/src'), ['/code/ui/src/a.ts']);

console.log('ok - the hints of a language server, without one');
