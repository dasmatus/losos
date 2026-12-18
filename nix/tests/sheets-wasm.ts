/* LosOS Sheets' browser packages, loaded the way the CSR page loads them:
 * the formula engine compiled from losos-project/common's crates/sheets-core
 * and the MDX renderer compiled from its crates/mdx. The page evaluates a formula in wasm before
 * committing it and renders an MDX cell with the box's sanitizer, so both
 * halves have to work in the same wasm stack. Run by nix/tests/sheets-wasm.nix. */

const [engine, mdx, asserts] = (Bun.argv.slice(2) as [string, string, string]);
const { default: assert } = await import(asserts);
const engineGlue = await import(`${engine}/losos_sheets_core.js`);
await engineGlue.default({ module_or_path: await Bun.file(`${engine}/losos_sheets_core_bg.wasm`).bytes() });
const mdxGlue = await import(`${mdx}/losos_mdx.js`);
await mdxGlue.default({ module_or_path: await Bun.file(`${mdx}/losos_mdx_bg.wasm`).bytes() });

const row = JSON.stringify({ price: 3, qty: 4, A: 2 });
const table = JSON.stringify([
  { _row: 1, A: 1 },
  { _row: 2, A: 2 },
  { _row: 3, A: 5 },
]);
assert.equal(JSON.parse(engineGlue.Formula.evaluate('=price*qty', row, table)), 12);
assert.equal(JSON.parse(engineGlue.Formula.evaluate('=SUM(A1:A3)', row, table)), 8);
assert.equal(JSON.parse(engineGlue.Formula.evaluate('=IF(price>2;"yes";"no")', row, table)), 'yes');
assert.match(engineGlue.Formula.toSql('=price*qty', 's_42'), /"price" \* "qty"/);
assert.match(engineGlue.Formula.toSql('=SUM(A1:A3)', 's_42'), /BETWEEN 1 AND 3/);
assert.equal(JSON.parse(engineGlue.Formula.parseFormula('=price*qty')).kind, 'binary');
assert.throws(() => engineGlue.Formula.toSql('=1; DROP TABLE x', 's_42'));

const rendered = JSON.parse(mdxGlue.Mdx.render('# Hello\n\n<script>alert(1)</script>\n[x](javascript:alert(1))', 'mdx'));
assert.match(rendered.html, /Hello/);
assert.doesNotMatch(rendered.html, /<script|javascript:/i);

console.log('losos-sheets wasm: ok');
