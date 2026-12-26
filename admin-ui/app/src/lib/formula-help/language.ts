/* Help with the formulas of Sheets and of papers while they are written
 * (backend/formula-help-core, built to WebAssembly). ./pkg is gitignored:
 * `bun run formula-help` writes it in a checkout and the Nix build copies
 * the losos-formula-help-wasm package into it. */

import { flawsIn, Loader, type Helper, type Words } from "@/components/editor/helper";
import init, { Formula } from "./pkg/losos_formula_help_core.js";
import wasmUrl from "./pkg/losos_formula_help_core_bg.wasm?url";

const loader = new Loader(() => init({ module_or_path: wasmUrl }));

function formulaHelp(open: (text: string) => Formula, words: Words, pairs?: readonly string[]): Helper {
  const read = (text: string): Formula | null => (loader.loaded ? open(text) : null);
  return { load: () => loader.load(), read, flaws: (text) => flawsIn(read(text)), words, ...(pairs && { pairs }) };
}

/** A column, by its name, and whether it holds formulas or words. */
export interface Column {
  name: string;
  formulas: boolean;
  text: boolean;
}

/** For a cell of a sheet with these columns, whose last row is `last`. */
export function sheetHelp(columns: readonly Column[], last: number): Helper {
  const table = JSON.stringify({ columns, last });
  return formulaHelp((text) => Formula.sheet(text, table), {
    open: /[\p{L}_][\p{L}\d_]*|[=(,:]/u,
    more: /^[\p{L}\d_]*$/u,
  });
}

/** For the TeX of an equation. Quotes are no pairs in it: `f'` is one. */
export const texHelp: Helper = formulaHelp(
  (text) => Formula.tex(text),
  { open: /\\[A-Za-z]*|\\(?:begin|end)\{[A-Za-z*]*/, more: /^\\?[A-Za-z*]*$/ },
  ["(", "[", "{"],
);
