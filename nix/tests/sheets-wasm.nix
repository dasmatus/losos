# Not a VM: the two WebAssembly packages the CSR Sheets page loads, driven
# the way the page drives them (nix/tests/sheets-wasm.ts): the formula
# engine's SQL/evaluate/parse exports and losos-mdx's sanitizer.
{
  pkgs,
  sheetsWasm,
  mdxWasm,
}:

pkgs.runCommand "losos-sheets-wasm-check" { nativeBuildInputs = [ pkgs.bun ]; } ''
  bun ${./sheets-wasm.ts} ${sheetsWasm} ${mdxWasm} ${../../admin-ui/app/tests/assert.ts}
  touch $out
''
