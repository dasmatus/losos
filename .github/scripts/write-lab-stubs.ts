// Throwaway tsc stubs for the gitignored Diagrams, mdx and sheets wasm
// packages (nix's labPkg supplies the real wasm-bindgen outputs; the #ci
// shell has no wasm-bindgen). Surfaces match what admin-ui/app/src imports
// so module resolution stays true. Run from admin-ui/app.
async function write(file: string, text: string) {
  await Bun.write(`${Bun.env.PWD}/${file}`, text);
}

await write("src/lab/core-pkg/losos_lab_core.js", "export default {};\n");
await write(
  "src/lab/core-pkg/losos_lab_core.d.ts",
  [
    "export class DiagramCore { constructor(...args: any[]); [key: string]: any; }",
    "export type InitInput = any;",
    "export function initSync(module?: any): any;",
    "export default function __wbg_init(module_or_path?: any): Promise<any>;",
    "",
  ].join("\n"),
);

await write("src/mdx/pkg/losos_mdx.js", "export default {};\n");
await write(
  "src/mdx/pkg/losos_mdx.d.ts",
  [
    "export function date(value: string, long: boolean, lang: string): string;",
    "export function mathml(tex: string, block: boolean): string | undefined;",
    "export function page(source: string, registry: string, page: string): string;",
    "export function render(source: string, flavour_name: string, resolver?: any, lang?: string | null): string;",
    "export function renderNote(source: string, flavour_name: string, resolver?: any): string;",
    "export function toNote(source: string): string;",
    "export function tree(source: string, flavour_name: string): string;",
    "export type InitInput = any;",
    "export function initSync(module?: any): any;",
    "export default function __wbg_init(module_or_path?: any): Promise<any>;",
    "",
  ].join("\n"),
);

await write("src/sheets/pkg/losos_sheets_core.js", "export default {};\n");
await write(
  "src/sheets/pkg/losos_sheets_core.d.ts",
  [
    "export function evaluate(source: string, row: string, table: string): string;",
    "export function parseFormula(source: string): string;",
    "export function toSql(source: string, table: string): string;",
    "export type InitInput = any;",
    "export function initSync(module?: any): any;",
    "export default function __wbg_init(module_or_path?: any): Promise<any>;",
    "",
  ].join("\n"),
);

for (const [dir, base] of [
  ["src/lab/core-pkg", "losos_lab_core"],
  ["src/mdx/pkg", "losos_mdx"],
  ["src/sheets/pkg", "losos_sheets_core"],
] as const) {
  await write(`${dir}/${base}_bg.wasm`, "");
  await write(`${dir}/${base}_bg.wasm.d.ts`, "declare const url: string;\nexport default url;\n");
}
