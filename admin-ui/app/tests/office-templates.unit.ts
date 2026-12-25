/* The store's document templates (backend/store-core/src/templates/*.tmplt)
 * in LosOS Office, checked without a browser: each one reads into the
 * editor with no problem and writes back byte for byte, every
 * <LetterPart> survives a fresh write, and a letter template's front
 * matter gives the blocks and marks the standard names.
 *
 *   bun tests/office-templates.unit.ts     (needs src/mdx/pkg: bun run mdx)
 */

import assert from './assert.ts';

Bun.plugin({
  name: 'wasm-url',
  setup(build) {
    build.onLoad({ filter: /\.wasm\?url$/ }, () => ({ contents: 'export default ""', loader: 'js' }));
  },
});

const wasm = await import(new URL('../src/mdx/pkg/losos_mdx.js', import.meta.url).href);
wasm.initSync({ module: await Bun.file(new URL('../src/mdx/pkg/losos_mdx_bg.wasm', import.meta.url)).arrayBuffer() });

const { parseMdx } = await import('../src/mdx/wasm.ts');
const { fromMdast } = await import('../src/mdx/from-mdast.ts');
const { toMdx } = await import('../src/mdx/to-mdx.ts');
const { schema } = await import('../src/mdx/schema.ts');
const { properties } = await import('../src/cloud/office/paper/page.ts');
const { letterOf, letterCss, letterPrintRule, markCount, millimetres } = await import('../src/cloud/office/paper/letter.ts');

// Beside lososd; the Nix check hands the folder over, as it is outside
// this package's source.
const given = Bun.env.LOSOS_STORE_TEMPLATES;
const folder = given ? new URL(`file://${given}/`) : new URL('../../../backend/store-core/src/templates/', import.meta.url);
const names = [...new Bun.Glob('*.tmplt').scanSync(folder.pathname)].sort();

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

check('there are twenty-four templates', () => assert.equal(names.length, 24));

for (const name of names) {
  const text = await Bun.file(new URL(name, folder)).text();
  check(`${name} reads, writes back unchanged and keeps its letter blocks`, () => {
    const { tree, problems } = parseMdx(text, 'mdx');
    assert.deepEqual(problems, []);
    const doc = fromMdast(tree, text);
    assert.equal(toMdx(doc), text);
    const rewritten = toMdx(schema.nodeFromJSON(doc.toJSON()));
    const parts = (s: string) => [...s.matchAll(/<LetterPart part="(\w+)">/g)].map((m) => m[1]);
    assert.deepEqual(parts(rewritten), parts(text));
    let raw = 0;
    doc.descendants((n) => {
      if (n.type.name === 'raw') raw++;
    });
    assert.equal(raw, 0, 'every block is one the editor draws');
  });
}

check('distances read in millimetres, centimetres, inches and points', () => {
  assert.equal(millimetres('45mm'), 45);
  assert.equal(millimetres('4,5cm'), 45);
  assert.equal(millimetres('1in'), 25.4);
  assert.equal(millimetres('72pt'), 25.4);
  assert.equal(millimetres('wide'), null);
});

const dinB = await Bun.file(new URL('din-5008-form-b.tmplt', folder)).text();
check('DIN 5008 Form B puts the window 45 mm down and draws three marks', () => {
  const text = dinB;
  const yaml = text.split('---\n')[1]!;
  const letter = letterOf(properties(yaml.trimEnd()))!;
  assert.deepEqual(letter.address, { top: 45, left: 20, width: 85, height: 45, zone: 17.7 });
  assert.equal(markCount(letter), 3);
  const css = letterCss(letter);
  assert.ok(css.includes('.paper-page.paper-letter .letter-address { position: absolute; margin: 0; width: 85mm;'), css);
  assert.ok(css.includes('.paper-print-letter .letter-address {') && css.includes('top: 0mm; left: -5mm;'), css);
  assert.ok(css.includes('.paper-letter-mark-2 {') && css.includes('top: 148.5mm;'), css);
  // The print's page margins are the letter's own, so the window prints
  // 45 mm down the sheet and not at the default rule's 25 mm.
  const rule = letterPrintRule(letter);
  assert.ok(rule.includes('margin: 45mm 20mm 20mm 25mm;'), rule);
  assert.ok(!rule.includes('counter(page)'), rule);
});

check('a document without `letter:` is no letter', () => assert.equal(letterOf({ page: { size: 'A4' } }), null));

if (failed > 0) {
  // Thrown, not printed: an uncaught error is what makes Bun exit non-zero.
  throw new Error(`${failed} failed`);
}
console.log('office templates: all passed');
