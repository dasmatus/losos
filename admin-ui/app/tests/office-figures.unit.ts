/* LosOS Office's numbered figures and GitHub Flavored Markdown in the
 * editor's model, checked without a browser: figures, references and
 * lists of figures read and write back as the same file, the editor's
 * numbers match losos-mdx's, and a link whose text is its address is
 * written bare, as GFM finds it again.
 *
 *   bun tests/office-figures.unit.ts     (needs src/mdx/pkg: bun run mdx)
 */

import assert from './assert.ts';

Bun.plugin({
  name: 'wasm-url',
  setup(build) {
    build.onLoad({ filter: /\.wasm\?url$/ }, () => ({ contents: 'export default ""', loader: 'js' }));
  },
});

const pkg = new URL('../src/mdx/pkg/losos_mdx.js', import.meta.url);
const wasm = await import(pkg.href);
wasm.initSync({ module: await Bun.file(new URL('../src/mdx/pkg/losos_mdx_bg.wasm', import.meta.url)).arrayBuffer() });

const lib = {
  ...(await import('../src/mdx/wasm.ts')),
  ...(await import('../src/mdx/from-mdast.ts')),
  ...(await import('../src/mdx/to-mdx.ts')),
  ...(await import('../src/mdx/schema.ts')),
  ...(await import('../src/cloud/office/paper/numbering.ts')),
};
const { EditorState, TextSelection } = await import('prosemirror-state');
const { insertRef } = await import('../src/cloud/office/paper/figure-commands.ts');
const { parseMdx, fromMdast, toMdx, schema, numberingOf, labelOf, findNumbered, renderMdx } = lib;

const read = (text: string) => {
  const { tree, problems } = parseMdx(text, 'mdx');
  return { doc: fromMdast(tree, text), problems };
};
const fresh = (doc: { toJSON(): unknown }) => schema.nodeFromJSON(doc.toJSON());

let failed = 0;
const check = (name: string, fn: () => void) => {
  try {
    fn();
    console.log(`ok   ${name}`);
  } catch (e) {
    failed++;
    console.log(`FAIL ${name}\n${(e as Error).stack ?? e}`);
  }
};

const FIGURES = `---
lang: sk
---

# Figures

See <Ref to="arch" /> and <Ref to="ports" />.

<Figure src="arch.png" alt="Boxes" caption="Architecture" id="arch" />

<Figure caption="Ports" id="ports">
| Port | Service |
| --- | --- |
| 80 | nginx |
</Figure>

<Figure caption="Setup" kind="listing">
\`\`\`nix
{ }
\`\`\`
</Figure>

<Table caption="Budget" id="budget">
<Row header><Cell>Item</Cell></Row>
</Table>

<Chart src="budget.sheet" title="Spending" id="spend" />

<ListOfFigures title="Figures" />

<ListOfFigures kind="table" />
`;

check('figures, references and lists read back untouched', () => {
  const { doc, problems } = read(FIGURES);
  assert.deepEqual(problems, []);
  const raw: string[] = [];
  doc.descendants((n) => {
    if (n.type.name.startsWith('raw')) raw.push(n.attrs.source);
  });
  assert.deepEqual(raw, []);
  assert.equal(toMdx(doc), FIGURES);
});

check('figures written afresh read back as the same document', () => {
  const { doc } = read(FIGURES);
  const written = toMdx(fresh(doc));
  const again = read(written);
  assert.deepEqual(again.problems, [], written);
  assert.deepEqual(again.doc.toJSON(), doc.toJSON(), written);
  assert.equal(toMdx(fresh(again.doc)), written);
});

check("the editor's numbers are the renderer's", () => {
  const { doc } = read(FIGURES);
  const list = numberingOf(doc);
  const labels = list.map((e: { id: string }) => `${e.id}=${labelOf(e, 'sk')}`);
  assert.deepEqual(labels, ['arch=Obr. 1', 'ports=Tabuľka 1', 'listing-1=Výpis 1', 'budget=Tabuľka 2', 'spend=Obr. 2']);
  const html = renderMdx(FIGURES, 'mdx').html;
  for (const e of list) assert.ok(html.includes(`id="${e.id}"`), e.id);
  for (const label of ['Obr. 1:', 'Tabuľka 1:', 'Výpis 1:', 'Tabuľka 2:', 'Obr. 2:']) assert.ok(html.includes(label), label);
  assert.equal(findNumbered(list, 'ports')?.number, 1);
  assert.equal(findNumbered(list, 'nothing'), null);
});

check('a link whose text is its address is written bare', () => {
  const link = schema.marks.link!;
  const p = schema.nodes.paragraph!;
  const at = (text: string, href: string) => schema.text(text, [link.create({ href })]);
  const doc = schema.nodes.doc!.create(null, [
    p.create(null, [schema.text('See '), at('https://losos.dasmat.us/a', 'https://losos.dasmat.us/a'), schema.text('.')]),
    p.create(null, [at('www.example.org', 'http://www.example.org'), schema.text(' or '), at('me@example.org', 'mailto:me@example.org')]),
    p.create(null, [schema.text('x'), at('https://glued.example', 'https://glued.example')]),
    p.create(null, [at('shown', 'https://elsewhere.example')]),
  ]);
  const written = toMdx(doc);
  assert.equal(
    written,
    'See https://losos.dasmat.us/a.\n\nwww.example.org or me@example.org\n\nx[https://glued.example](https://glued.example)\n\n[shown](https://elsewhere.example)\n',
  );
  assert.deepEqual(read(written).doc.toJSON(), doc.toJSON());
});

check('task lists keep their boxes', () => {
  const text = '- [x] done\n- [ ] todo\n';
  const { doc } = read(text);
  assert.equal(toMdx(fresh(doc)), text);
});

check('an address followed by a footnote keeps both', () => {
  const text = 'see https://losos.dasmat.us[^1]\n\n[^1]: Handbook\n';
  const { doc } = read(text);
  assert.equal(toMdx(fresh(doc)), text);
});

check("a made-up id never takes one an author wrote, as in losos-mdx", () => {
  const text = '<Figure src="a.png" caption="A" id="figure-2" />\n\n<Figure src="b.png" caption="B" />\n';
  const ids = numberingOf(read(text).doc).map((e: { id: string }) => e.id);
  assert.deepEqual(ids, ['figure-2', 'figure-2-2']);
  const html = renderMdx(text, 'mdx').html;
  for (const id of ids) assert.ok(html.includes(`id="${id}"`), id);
});

check('a figure kept as written still takes its number', () => {
  const text = '<Figure src="a.png">Rich *caption*</Figure>\n\n<Figure src="b.png" caption="Next" />\n';
  const { doc } = read(text);
  assert.equal(doc.firstChild?.type.name, 'raw', 'the rich caption is kept as written');
  const labels = numberingOf(doc).map((e: { kind: string; number: number }) => labelOf(e, 'en'));
  assert.deepEqual(labels, ['Figure 1', 'Figure 2']);
  assert.ok(renderMdx(text, 'mdx').html.includes('Figure 2:</span> Next'));
});

check('a reference pins the id of a figure that had none', () => {
  const { doc } = read('<Figure src="a.png" caption="A" />\n\n<Figure src="b.png" caption="B" />\n\nSee it.\n');
  let state = EditorState.create({ doc, selection: TextSelection.atEnd(doc) });
  assert.ok(insertRef(state, (tr) => (state = state.apply(tr))));
  const out = toMdx(fresh(state.doc));
  assert.ok(out.includes('<Figure src="b.png" caption="B" id="figure-2" />'), out);
  assert.ok(out.includes('<Ref to="figure-2" />'), out);
});

if (failed > 0) throw new Error(`${failed} failed`);
console.log('office figures: all passed');
