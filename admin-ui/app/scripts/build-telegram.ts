/* The LosOS app inside Telegram, on Bun's bundler: telegram.html and
 * src/telegram/ into a folder the public site serves at /telegram/
 * (.github/workflows/handbook.yml).
 *
 *   bun scripts/build-telegram.ts [folder]    dist-telegram/telegram without one
 */
import tailwind from "bun-plugin-tailwind";
import { production } from "../build";

const root = `${import.meta.dirname}/..`;
const out = Bun.argv[2] ?? `${root}/dist-telegram/telegram`;

const result = await Bun.build({
  ...production,
  entrypoints: [`${root}/telegram.html`],
  outdir: out,
  target: "browser",
  publicPath: "/telegram/",
  external: ["/assets/slop-sans-*"], // the font, which this build does not carry
  plugins: [tailwind],
  naming: { entry: "[name].[ext]", chunk: "assets/[name]-[hash].[ext]", asset: "assets/[name]-[hash].[ext]" },
});
await Bun.$`mv ${out}/telegram.html ${out}/index.html`;
for (const output of result.outputs) console.log(output.path, output.size);
