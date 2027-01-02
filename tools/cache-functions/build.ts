/* Bundles each function to dist/<name>/index.mjs, the file Neon runs. */
for (const name of ["history", "releases"]) {
  const built = await Bun.build({
    entrypoints: [`${import.meta.dir}/src/${name}.ts`],
    outdir: `${import.meta.dir}/dist/${name}`,
    naming: "index.mjs",
    target: "node",
    format: "esm",
    minify: true,
  });
  for (const output of built.outputs) console.log(`${name}: ${output.size} bytes`);
}
