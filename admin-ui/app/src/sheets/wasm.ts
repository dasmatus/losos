/* LosOS Sheets' formula engine in the browser, compiled from
 * losos-project/common's crates/sheets-core (the same source lososd uses). The page computes a
 * formula optimistically while the box commits it; a preview of the SQL
 * expression is shown in the query view. Strings in, JSON out, like
 * src/mdx/wasm.ts, which renders the MDX cells beside it.
 *
 * ./pkg is gitignored: `bun run sheets` writes it in a checkout and the
 * Nix build copies the losos-sheets-wasm package into it. */

import init, { Formula } from "./pkg/losos_sheets_core.js";
import wasmUrl from "./pkg/losos_sheets_core_bg.wasm?url";

let ready: Promise<unknown> | null = null;

export function loadSheetsEngine(): Promise<unknown> {
  ready ??= init({ module_or_path: wasmUrl }) as Promise<unknown>;
  return ready;
}

export async function formulaValue(
  source: string,
  row: Record<string, unknown>,
  table: Record<string, unknown>[],
): Promise<unknown> {
  await loadSheetsEngine();
  return JSON.parse(Formula.evaluate(source, JSON.stringify(row), JSON.stringify(table)));
}

export async function formulaSql(source: string, table: string): Promise<string> {
  await loadSheetsEngine();
  return Formula.toSql(source, table);
}

export async function formulaTree(source: string): Promise<unknown> {
  await loadSheetsEngine();
  return JSON.parse(Formula.parseFormula(source));
}
