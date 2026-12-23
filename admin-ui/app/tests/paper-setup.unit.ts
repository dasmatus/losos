/* A LosOS Office document's look from its front matter and its template,
 * checked without a browser: the keys read as setup.ts promises, the
 * document's own win over the template's, the title page ends at the first
 * page break and nowhere else, chapters number from the level the document
 * writes them at, the print's page rule follows the look, and a template
 * path reads from the document's folder.
 *
 *   bun tests/paper-setup.unit.ts        (needs src/mdx/pkg: bun run mdx)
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

const { parseMdx } = await import('../src/mdx/wasm.ts');
const { fromMdast } = await import('../src/mdx/from-mdast.ts');
const { EditorState } = await import('prosemirror-state');
const { schema } = await import('../src/mdx/schema.ts');
const { setupOf, merged, lengthOf } = await import('../src/cloud/office/paper/setup.ts');
const { builtIn } = await import('../src/cloud/office/paper/templates.ts');
const { layoutPlugin, layoutOf, setTemplate } = await import('../src/cloud/office/paper/layout.ts');
const { setupPrintRule } = await import('../src/cloud/office/paper/setup-style.ts');
const { templatePath, frontMatterOf, fromTemplate } = await import('../src/cloud/office/paper/template-source.ts');

const stateOf = (text: string, base: Record<string, unknown> = {}) => {
  const { tree } = parseMdx(text, 'mdx');
  return EditorState.create({ schema, doc: fromMdast(tree, text), plugins: [layoutPlugin(base)] });
};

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

check('the look reads every key, and refuses what CSS could be fooled by', () => {
  const s = setupOf({
    standard: 'ÖNORM A 1080',
    page: {
      margins: { top: '25mm', right: 15, bottom: '2.5cm', left: '25mm' },
      font: 'Times New Roman',
      fontSize: 12,
      lineSpacing: 1.5,
      align: 'justify',
      paragraph: { indent: '12.5mm', spacing: '6pt' },
      numbers: 'bottom-center-dashed',
      titlePage: true,
      firstPageNumber: false,
    },
    headings: { numbered: true, sizes: ['16pt', '14pt', 'red'], center: 1, bold: false, pageBreakBefore: 1 },
  });
  assert.deepEqual(s.margins, { top: '25mm', right: '15mm', bottom: '2.5cm', left: '25mm' });
  assert.equal(s.font, 'Times New Roman');
  assert.equal(s.fontSize, '12pt');
  assert.equal(s.align, 'justify');
  assert.equal(s.indent, '12.5mm');
  assert.equal(s.numbers, 'bottom-center-dashed');
  assert.deepEqual(s.headings.sizes, ['16pt', '14pt', '']);
  assert.equal(s.headings.bold, false);
  assert.equal(s.standard, 'ÖNORM A 1080');
  assert.ok(s.styled);
  assert.equal(setupOf({ page: { font: 'x"; } body { color: red' } }).font, null);
  assert.equal(lengthOf('1e3mm', 'mm'), null);
  assert.equal(setupOf({ page: { size: 'A5' } }).styled, false);
});

check("the document's own keys win over the template's", () => {
  const look = merged(builtIn('stn-01-6910')!, { page: { align: 'left' }, headings: { numbered: true } });
  const s = setupOf(look);
  assert.equal(s.align, 'left');
  assert.equal(s.font, 'Times New Roman');
  assert.ok(s.headings.numbered);
  assert.equal(s.margins!.right, '15mm');
});

const thesis = `---
template: stn-01-6910
headings:
  numbered: true
---

Institute

# Topic

<PageBreak />

## One

Text.

<PageBreak />

### One point one

## Two
`;

check('the title page ends at the first page break, not at the last', () => {
  let state = stateOf(thesis);
  assert.equal(layoutOf(state)!.titleEnd, null, 'no title page before the template arrives');
  state = state.apply(setTemplate(state.tr, builtIn('stn-01-6910')!));
  const layout = layoutOf(state)!;
  assert.ok(layout.titleEnd !== null);
  const titled: string[] = [];
  layout.decorations.find().forEach((d) => {
    const spec = (d as unknown as { type: { attrs: Record<string, string> } }).type.attrs;
    if (spec.class?.includes('paper-title-block')) titled.push(state.doc.nodeAt(d.from)!.textContent);
  });
  assert.deepEqual(titled, ['Institute', 'Topic']);
});

check('chapters number from the level the document writes them at, past the title page', () => {
  let state = stateOf(thesis);
  state = state.apply(setTemplate(state.tr, builtIn('stn-01-6910')!));
  const heads = layoutOf(state)!.headings.map((h) => `${h.number} ${h.text} ${h.depth}`);
  assert.deepEqual(heads, ['1 One 1', '1.1 One point one 2', '2 Two 1']);
});

check('the print rule follows the look', () => {
  const stn = setupOf(builtIn('stn-01-6910')!);
  const rule = setupPrintRule(stn, null, null);
  assert.ok(rule.includes('size: 210mm 297mm'), rule);
  assert.ok(rule.includes('margin: 25mm 15mm 25mm 25mm'), rule);
  assert.ok(rule.includes('@bottom-center { content: counter(page);'), rule);
  assert.ok(rule.includes('@page :first { @bottom-center { content: none; } }'), rule);
  const dashed = setupPrintRule(setupOf({ page: { numbers: 'bottom-center-dashed' } }), null, null);
  assert.ok(dashed.includes('"- " counter(page) " -"'), dashed);
  assert.ok(!dashed.includes(':first'), dashed);
  const footer = setupPrintRule(stn, null, ['Page ', null]);
  assert.ok(footer.includes('content: "Page " counter(page)'), footer);
});

check('a template path reads from the document folder, a leading slash from the top', () => {
  assert.equal(templatePath('Work/Reports', 'thesis.tmplt'), 'Work/Reports/thesis.tmplt');
  assert.equal(templatePath('Work/Reports', '../Templates/a.tmpltx'), 'Work/Templates/a.tmpltx');
  assert.equal(templatePath('Work', '/Templates/a.tmplt'), 'Templates/a.tmplt');
  assert.equal(templatePath('', '../../x.tmplt'), 'x.tmplt');
});

check('a document from a template names it and keeps its text', () => {
  const tmpl = '---\npage:\n  font: Arial\n---\n\n# Title\n\nBody\n';
  assert.deepEqual(frontMatterOf(tmpl), { page: { font: 'Arial' } });
  assert.equal(fromTemplate(tmpl, 'Templates/Letter.tmplt'), '---\ntemplate: "/Templates/Letter.tmplt"\n---\n\n# Title\n\nBody\n');
});

check('a document from a template keeps the keys that are not its look', () => {
  const tmpl = '---\ntitle: Letter\nlang: sk\npage:\n  font: Arial\nletter:\n  address:\n    top: 45mm\nheadings:\n  bold: true\n---\n\nBody\n';
  assert.equal(fromTemplate(tmpl, 'T/L.tmplt'), '---\ntemplate: "/T/L.tmplt"\nlang: sk\nletter:\n  address:\n    top: 45mm\n---\n\nBody\n');
});

if (failed > 0) throw new Error(`${failed} failed`);
console.log('paper setup: all passed');
