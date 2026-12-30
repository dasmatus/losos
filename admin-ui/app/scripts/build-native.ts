/* The LosOS app's frontend, on Bun's bundler: native.html and src/native/
 * into dist-native/, the directory src-tauri/tauri.conf.json embeds
 * (build.frontendDist). Same Tailwind plugin and defines as build.ts.
 *
 *   bun scripts/build-native.ts [--dev]
 */
import tailwind from "bun-plugin-tailwind";

const root = `${import.meta.dirname}/..`;
const out = `${root}/dist-native`;
const dev = Bun.argv.includes("--dev");

// A relative name: Bun's rm refuses the mixed separators of a Windows path.
await Bun.$`rm -rf dist-native`.cwd(root);
const result = await Bun.build({
  entrypoints: [`${root}/native.html`],
  outdir: out,
  target: "browser",
  publicPath: "/", // the app serves this folder at its root
  external: ["/assets/slop-sans-*"], // the font, which this build does not carry
  minify: !dev,
  sourcemap: dev ? "linked" : "none",
  plugins: [tailwind],
  define: { "process.env.NODE_ENV": JSON.stringify(dev ? "development" : "production") },
  naming: { entry: "[name].[ext]", chunk: "assets/[name]-[hash].[ext]", asset: "assets/[name]-[hash].[ext]" },
  throw: false,
});
if (!result.success) {
  for (const log of result.logs) console.error(log);
  process.exit(1);
}
for (const output of result.outputs) console.log(output.path, output.size);
