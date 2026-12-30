/* Text with a fixed value in it must come out of the production build whole
 * (build.ts, `production`). Bun 1.4 folds `${x} ${30})` wrongly when both the
 * React Compiler and its syntax minifier are on: the end is dropped, and an
 * SVG position written that way is one the browser ignores. */
import assert from "./assert.ts";
import { production } from "../build.ts";

const folder = `${Bun.env.TMPDIR ?? "/tmp"}/losos-minified-text-${crypto.randomUUID()}`;
const source = [
  'import { createElement } from "react";',
  'import { renderToStaticMarkup } from "react-dom/server";',
  "enum View { X = 166, Y = 30 }",
  'const word = "wide";',
  "function Tail({ n }: { n: number }) { return <g id={`tail(${View.X + n} ${View.Y})`} />; }",
  "function Head({ n }: { n: number }) { return <g id={`head(${View.Y} ${n})`} />; }",
  "function Middle({ n }: { n: number }) { return <g id={`middle(${n} ${View.X} ${word}) by ${n}.`} />; }",
  "export default [Tail, Head, Middle].map((Part) => renderToStaticMarkup(createElement(Part, { n: 4 })));",
].join("\n");

/* What the three components write in a bundle built with `minify`. */
async function written(minify: Bun.BuildConfig["minify"]): Promise<string[]> {
  const result = await Bun.build({ ...production, minify, entrypoints: [`${folder}/text.tsx`], outdir: `${folder}/${crypto.randomUUID()}`, target: "bun" });
  const page = (await import(result.outputs[0]!.path)) as { default: string[] };
  return page.default;
}

const whole = ['<g id="tail(170 30)"></g>', '<g id="head(30 4)"></g>', '<g id="middle(4 166 wide) by 4."></g>'];
try {
  await Bun.write(`${folder}/text.tsx`, source);
  // Beside the app in the Nix check, at the root of the repository elsewhere.
  const modules = Bun.resolveSync("react/package.json", import.meta.dir).replace(/\/react\/package\.json$/, "");
  await Bun.$`ln -s ${modules} ${folder}/node_modules`;
  assert.deepEqual(await written(production.minify), whole, "the production build loses text");
  assert.notDeepEqual(await written(true), whole, "Bun keeps the text now: build.ts can minify syntax again");
} finally {
  await Bun.$`rm -rf ${folder}`;
}
console.log("ok: the production build keeps text whole");
