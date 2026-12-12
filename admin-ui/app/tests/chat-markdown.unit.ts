/* The chat Markdown neutraliser: what a message must not trigger, left
 * alone inside code.
 *
 *   bun tests/chat-markdown.unit.ts
 */

import assert from './assert.ts';

const { hasMarkdownSyntax, neutralizeChatMarkdown } = await import('../src/chat/markdown-body.tsx');

const ZWSP = '\u200B';

assert.equal(neutralizeChatMarkdown('%%comment%%'), `\n%${ZWSP}%comment%${ZWSP}%`);
assert.equal(neutralizeChatMarkdown('[[Note]]'), `\n[${ZWSP}[Note]${ZWSP}]`);
assert.equal(neutralizeChatMarkdown('![[picture.png]]'), `\n![${ZWSP}[picture.png]${ZWSP}]`);
assert.equal(neutralizeChatMarkdown('[^1]'), `\n[${ZWSP}^1]`);
assert.equal(neutralizeChatMarkdown('plain'), '\nplain');

assert.equal(neutralizeChatMarkdown('`[[x]] %% [^1]`'), '\n`[[x]] %% [^1]`');
assert.equal(neutralizeChatMarkdown('```\n[[x]] %% [^1] ![[y]]\n```'), '\n```\n[[x]] %% [^1] ![[y]]\n```');
assert.equal(neutralizeChatMarkdown('`[[x]]` [[y]]'), `\n\`[[x]]\` [${ZWSP}[y]${ZWSP}]`);

assert.equal(neutralizeChatMarkdown('---\ntitle: x\n---\n# Hi').startsWith('\n'), true);
assert.equal(neutralizeChatMarkdown('---\ntitle: x\n---\n# Hi').includes(`%${ZWSP}%`), false);

assert.equal(hasMarkdownSyntax('hello'), false);
assert.equal(hasMarkdownSyntax('hello *there*'), true);
assert.equal(hasMarkdownSyntax('hello _there_'), true);
assert.equal(hasMarkdownSyntax('hello ~there~'), true);
assert.equal(hasMarkdownSyntax('hello `there`'), true);
assert.equal(hasMarkdownSyntax('# heading'), true);
assert.equal(hasMarkdownSyntax('a > b'), true);
assert.equal(hasMarkdownSyntax('[x]'), true);
assert.equal(hasMarkdownSyntax('x | y'), true);
assert.equal(hasMarkdownSyntax('$x$'), true);
assert.equal(hasMarkdownSyntax('x = y'), true);
assert.equal(hasMarkdownSyntax('a < b'), true);
assert.equal(hasMarkdownSyntax('a\\b'), true);
assert.equal(hasMarkdownSyntax('\n- x'), true);
assert.equal(hasMarkdownSyntax('\n+ x'), true);
assert.equal(hasMarkdownSyntax('\n1. x'), true);
assert.equal(hasMarkdownSyntax('\n2. x'), false);

console.log('chat markdown neutraliser: ok');
