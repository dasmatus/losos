/* The pure half of the changed files (src/repos/diff/): a patch as rows and
 * as pairs, the colours of a hunk, the words that changed, the tree, and
 * which thread is on which line. */

import type { LineComment } from '../src/repos/api.ts';
import { colourRows, cutLines, mark, type Piece } from '../src/repos/diff/colours.ts';
import { isPicture, languageOf } from '../src/repos/diff/file.ts';
import { pictureAddress } from '../src/repos/diff/pictures.tsx';
import { pairRows, parsePatch } from '../src/repos/diff/rows.ts';
import { talkOf, threadAt, threads } from '../src/repos/diff/threads.ts';
import { buildTree, type TreeFolder } from '../src/repos/diff/tree.ts';
import { changedWords, type Span } from '../src/repos/diff/words.ts';
import assert from './assert.ts';
import { fixtureChange } from './repos-files-fixtures.ts';

const patch = ['@@ -3,4 +3,5 @@ fn main() {', ' let a = 1;', '-let old = 2;', '-gone();', '+let new = 2;', '+two();', '+three();', ' /* a', ''].join('\n');
const rows = parsePatch(patch);

assert.deepEqual(
  rows.map(({ kind, old, new: next }) => [kind, old, next]),
  [['hunk', null, null], ['ctx', 3, 3], ['del', 4, null], ['del', 5, null], ['add', null, 4], ['add', null, 5], ['add', null, 6], ['ctx', 6, 7]],
);
assert.deepEqual(
  pairRows(rows).map(({ left, right }) => [left, right]),
  [[0, null], [1, 1], [2, 4], [3, 5], [null, 6], [7, 7]],
  'a run of removed lines sits beside the added ones',
);
const noNewline = parsePatch('@@ -1 +1 @@\n-a\n\\ No newline at end of file\n+a');
assert.deepEqual(pairRows(noNewline).map(({ left, right }) => [left, right]), [[0, null], [1, 3], [2, null]], 'a note does not part a pair');

// A comment over three lines is a comment on each of them.
const cut = cutLines('<span class="hljs-comment">/* a\n b &amp;lt;\n*/</span> x &lt; <span class="hljs-string">&quot;<span class="hljs-subst">y</span></span>');
assert.deepEqual(cut.map((line) => line.map(({ text }) => text)), [['/* a'], [' b &lt;'], ['*/', ' x < ', '"', 'y']]);
assert.deepEqual(cut[1]?.[0]?.classes, ['hljs-comment']);
assert.deepEqual(cut[2]?.at(-1)?.classes, ['hljs-string', 'hljs-subst']);

const classesOf = (line: readonly Piece[] | undefined) => (line ?? []).flatMap(({ classes }) => classes);
const textOf = (line: readonly Piece[] | undefined) => (line ?? []).map(({ text }) => text).join('');
const comment = parsePatch(['@@ -1,4 +1,4 @@', ' /* The first line,', '-   let was = 1;', '+   let is = 1;', '    and the last. */', ' let x = "1";'].join('\n'));
const coloured = colourRows(comment, 'rust');
for (const place of [1, 2, 3, 4]) assert.deepEqual([...new Set(classesOf(coloured[place]))], ['hljs-comment'], `row ${place} is all comment`);
assert.ok(classesOf(coloured[5]).includes('hljs-string'));
comment.forEach((row, place) => assert.equal(textOf(coloured[place]), row.text, 'no text is lost'));
assert.deepEqual(coloured[2]?.filter(({ marked }) => marked).map(({ text }) => text), ['was']);
assert.deepEqual(coloured[3]?.filter(({ marked }) => marked).map(({ text }) => text), ['is']);
// The old text never colours the new one: only the old side opens a comment.
const sides = colourRows(parsePatch('@@ -1,2 +1,2 @@\n-/* open\n+let a = 1;\n let b = 2;'), 'rust');
assert.ok(!classesOf(sides[3]).includes('hljs-comment'), 'an unchanged line has the colours of the new side');
assert.deepEqual(colourRows(parsePatch('@@ -1 +1 @@\n <a>'), 'unknown')[1], [{ text: '<a>', classes: [], marked: false }]);

const picked = (line: string, spans: readonly Span[]) => spans.map(([from, to]) => line.slice(from, to));
const words = (old: string, next: string) => {
  const [a, b] = changedWords(old, next);
  return [picked(old, a), picked(next, b)];
};
assert.deepEqual(words('{agents,edge,', '{admission,agents,edge,'), [[], ['admission,']]);
assert.deepEqual(words('let a = one two;', 'let a = three four;'), [['one two'], ['three four']], 'a space between two marks is marked');
assert.deepEqual(words('Tomatoes in May.', 'return null;'), [[], []], 'two different lines have no marks');
assert.deepEqual(words('  same', 'same'), [['  '], []]);
const long = 'word '.repeat(4000);
assert.deepEqual(words(`${long}a`, `${long}b`), [['a'], ['b']], 'a long line is compared at its ends');
assert.deepEqual(
  mark([{ text: 'ab', classes: ['x'], marked: false }, { text: 'cd', classes: [], marked: false }], [[1, 3]]).map(({ text, marked }) => [text, marked]),
  [['a', false], ['b', true], ['c', true], ['d', false]],
);

for (const [path, language] of [['a/b.rs', 'rust'], ['x.TSX', 'typescript'], ['Cargo.lock', 'ini'], ['flake.lock', 'json'], ['nix/Dockerfile', 'dockerfile'], ['LICENSE', ''], ['.gitignore', 'gitignore']]) {
  assert.equal(languageOf(path ?? ''), language);
}
assert.ok(isPicture('a/B.PNG') && !isPicture('logo.svg') && !isPicture('png'));
const ends = { owner: 'eva', repo: 'notes', base: null, head: null };
assert.equal(pictureAddress(ends, 'ab', 'my img/a#1.png'), '/repos/api/v1/repos/eva/notes/raw/ab/my%20img/a%231.png');

const drawn = (folder: TreeFolder): unknown[] =>
  folder.entries.map((entry) => ('folder' in entry ? [entry.folder.name, drawn(entry.folder)] : entry.file.filename));
const files = ['README.md', 'admin-ui/app/src/a.ts', 'admin-ui/app/src/lib/b.ts', 'backend/c.rs'].map((filename) => fixtureChange({ filename }));
assert.deepEqual(drawn(buildTree(files)), ['README.md', ['admin-ui/app/src', ['admin-ui/app/src/a.ts', ['lib', ['admin-ui/app/src/lib/b.ts']]]], ['backend', ['backend/c.rs']]]);
assert.deepEqual(drawn(buildTree(files, ' APP b.t')), [['admin-ui/app/src/lib', ['admin-ui/app/src/lib/b.ts']]]);
assert.deepEqual(drawn(buildTree(files, 'nothing')), []);

const said = (over: Partial<LineComment>): LineComment => ({
  id: 1, review_id: 1, in_reply_to: null, user: { login: 'eva' }, path: 'a', line: 4, side: 'old', commit_id: '',
  body: '', resolved: false, resolved_by: null, created_at: '', ...over,
});
const all = threads([said({}), said({ id: 2, in_reply_to: 1 }), said({ id: 3, line: 99 }), said({ id: 4, path: 'b' })]);
const nothing = async () => {};
const review = {
  threads: all, pending: [{ path: 'b', line: 1, side: 'new' as const, body: '' }, { path: 'a', line: 4, side: 'new' as const, body: '' }],
  addPending: () => {}, dropPending: () => {}, commentNow: nothing, reply: nothing, resolve: nothing, canComment: true,
};
const talk = talkOf('a', rows, review);
assert.deepEqual([...talk.lines.keys()].sort(), ['new:4', 'old:4']);
assert.equal(talk.lines.get('new:4')?.pending[0]?.index, 1, 'a waiting comment keeps its place among all of them');
assert.deepEqual(talk.outdated.map(({ root }) => root.id), [3]);
assert.equal(threadAt('#comment-2', all)?.root.id, 1, 'a reply leads to its thread');
assert.equal(threadAt('#elsewhere', all), undefined);
console.log('ok');
