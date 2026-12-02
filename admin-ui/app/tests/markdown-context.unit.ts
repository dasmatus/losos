/* What a right-click in the Markdown editor lands on (src/cloud/office/markdown/context.ts):
 * a Markdown link, an autolink, a wiki link, or a bare URL, at a character offset.
 *
 *   bun tests/markdown-context.unit.ts
 */

import assert from './assert.ts';

const { linkAt } = await import('../src/cloud/office/markdown/context.ts');

const hit = (href: string, wiki = false) => ({ href, wiki });

assert.deepEqual(linkAt('see [x](https://e.com) here', 6), hit('https://e.com'));
assert.deepEqual(linkAt('see [x](https://e.com) here', 4), hit('https://e.com'));
assert.deepEqual(linkAt('see [x](https://e.com) here', 4 + '[x](https://e.com)'.length), hit('https://e.com'));
assert.equal(linkAt('see [x](https://e.com) here', 4 + '[x](https://e.com)'.length + 1), null);
assert.deepEqual(linkAt('a [label](href) b', 3), hit('href'));
assert.deepEqual(linkAt('a [label](href "title") b', 3), hit('href'));
assert.deepEqual(linkAt('a [label](<href>) b', 3), hit('href'));
assert.deepEqual(linkAt('a [label](<href> "title") b', 3), hit('href'));
assert.deepEqual(linkAt('a [label](  href  ) b', 3), hit('href'));
assert.deepEqual(linkAt('<https://e.com>', 5), hit('https://e.com'));
assert.deepEqual(linkAt('x <https://e.com> y', 2), hit('https://e.com'));
assert.deepEqual(linkAt('go https://e.com now', 4), hit('https://e.com'));
assert.deepEqual(linkAt('go http://e.com/x now', 4), hit('http://e.com/x'));
assert.deepEqual(linkAt('[[Note]]', 3), hit('Note', true));
assert.deepEqual(linkAt('[[Note|alias]]', 3), hit('Note', true));
assert.deepEqual(linkAt('[[Note#Heading]]', 3), hit('Note#Heading', true));
assert.deepEqual(linkAt('[[Note|alias]]', 7), hit('Note', true));
assert.deepEqual(linkAt('x [[Note|alias]] y', 3), hit('Note', true));
assert.equal(linkAt('plain text', 3), null);
assert.deepEqual(linkAt('[[Note]]', '[[Note]]'.length), hit('Note', true));
assert.equal(linkAt('[[Note]]', '[[Note]]'.length + 1), null);

console.log('markdown context: ok');
