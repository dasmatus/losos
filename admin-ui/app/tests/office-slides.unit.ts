/* The Markdown deck's slide management (src/cloud/office/markdown/slides.ts),
 * checked without a browser: splitting, rebuilding, duplicating, removing
 * and moving slides while the properties at the top stay put. */

import assert from './assert.ts';

// The notes renderer pulls in katex and losos-mdx; only front-matter
// splitting (pure) and sanitising (not called here) are needed.
Bun.plugin({
  name: 'stub-notes-markdown',
  setup(build) {
    build.onResolve({ filter: /notes\/markdown$/ }, () => ({ path: 'stub-notes', namespace: 'stub' }));
    build.onLoad({ filter: /.*/, namespace: 'stub' }, () => ({
      contents: `
        const FRONT = /^---[ \\t]*\\r?\\n([\\s\\S]*?)\\r?\\n(?:---|\\.\\.\\.)[ \\t]*(?:\\r?\\n|$)/;
        export function splitFrontMatter(source) {
          const m = FRONT.exec(source);
          if (m === null) return { yaml: null, body: source, lines: 0 };
          return { yaml: m[1] ?? "", body: source.slice(m[0].length), lines: m[0].split("\\n").length - 1 };
        }
        export const sanitize = (s) => s;
      `,
      loader: 'js',
    }));
  },
});

const { slidesText, duplicateSlideAt, deleteSlideAt, moveSlideAt, slideAtCursor, splitSlides, slideAt } = await import('../src/cloud/office/markdown/slides.ts');

const FRONT = '---\nslides: true\n---\n\n';
const DECK = `${FRONT}## One\n\ntext\n\n---\n\n## Two\n\n---\n\n## Three\n`;

// A CodeMirror view, only as much as the slide helpers read.
function fakeView(text: string, cursorLine = 0) {
  const lineStarts = [0];
  for (let i = 0; i < text.length; i++) if (text[i] === '\n') lineStarts.push(i + 1);
  const lineAt = (pos: number) => {
    let n = 1;
    while (n < lineStarts.length && lineStarts[n]! <= pos) n++;
    return { number: n };
  };
  const view = {
    state: { doc: { toString: () => view.text, lineAt }, selection: { main: { head: lineStarts[Math.min(cursorLine, lineStarts.length - 1)] ?? 0 } } },
    text,
    dispatched: null as null | { from: number; to: number; insert: string },
    focused: false,
    dispatch(spec: { changes: { from: number; to: number; insert: string } }) {
      view.dispatched = spec.changes;
      view.text = text.slice(0, spec.changes.from) + spec.changes.insert + text.slice(spec.changes.to);
    },
    focus() {
      view.focused = true;
    },
  };
  return view;
}

// splitSlides / slideAt basics with properties kept out.
{
  const slides = splitSlides(DECK);
  assert.equal(slides.length, 3);
  assert.equal(slides[0]!.source.trim(), '## One\n\ntext');
  assert.ok(slides[0]!.source.includes('## One'));
  assert.equal(slideAt(slides, slides[2]!.line + 1), 2);
}

// slidesText keeps front matter and rejoins with `---`.
{
  const slides = splitSlides(DECK);
  const out = slidesText(DECK, slides.slice(1));
  assert.ok(out.startsWith(FRONT));
  assert.ok(!out.includes('## One'));
  assert.ok(out.includes('## Two') && out.includes('## Three'));
  assert.equal((out.match(/^---$/gm) ?? []).length, 3); // properties' open and close + one separator
}

// slideAtCursor finds the slide the cursor is in.
{
  const slides = splitSlides(DECK);
  const view = fakeView(DECK, slides[1]!.line + 1);
  assert.equal(slideAtCursor(view as never), 1);
}

// duplicateSlideAt inserts a copy after; deleteSlideAt removes; moveSlideAt swaps.
{
  const view = fakeView(DECK, splitSlides(DECK)[1]!.line);
  assert.equal(duplicateSlideAt(view as never, 1), true);
  const after = splitSlides(view.text);
  assert.equal(after.length, 4);
  assert.equal(after[1]!.source, after[2]!.source);
  assert.ok(view.focused);
}
{
  const view = fakeView(DECK, 0);
  assert.equal(deleteSlideAt(view as never, 0), true);
  const after = splitSlides(view.text);
  assert.equal(after.length, 2);
  assert.ok(!view.text.includes('## One'));
  assert.ok(view.text.startsWith(FRONT));
}
{
  const view = fakeView(DECK, 0);
  assert.equal(moveSlideAt(view as never, 1, 0), true);
  const after = splitSlides(view.text);
  assert.equal(after.length, 3);
  assert.ok(after[0]!.source.includes('## Two'));
  assert.ok(after[1]!.source.includes('## One'));
  assert.equal(moveSlideAt(view as never, -1, 0), false); // nothing above the first
}
{
  // Never the last slide; nothing outside the deck.
  const view = fakeView(`${FRONT}## Only\n`, 0);
  assert.equal(deleteSlideAt(view as never, 0), false);
  assert.equal(view.text, `${FRONT}## Only\n`);
}

console.log('ok office markdown slides');
