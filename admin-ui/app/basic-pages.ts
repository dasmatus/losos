/* What the pages for a browser with JavaScript off (/basic/, the `basic`
 * plugin in backend/plugins/basic/) read from this build. They are drawn by
 * lososd in Rust, in this bundle's stylesheet, and nginx sends /basic/ to
 * lososd, so the files under dist/basic/ are never served. */

/* The catalogue in src/i18n/, once per language as plain JSON,
 * basic/messages.<locale>.json, a key to its text or its plural forms. */
async function messages(root: string, dist: string): Promise<void> {
  // Bun runs the TypeScript catalogue as it is.
  const { MESSAGES } = (await import(`${root}/src/i18n/index.ts`)) as {
    MESSAGES: Record<string, Record<"en" | "sk" | "de", unknown>>;
  };
  for (const locale of ["en", "sk", "de"] as const) {
    const out: Record<string, unknown> = {};
    for (const [key, entry] of Object.entries(MESSAGES)) out[key] = entry[locale];
    await Bun.write(`${dist}/basic/messages.${locale}.json`, JSON.stringify(out));
  }
}

/* The setup's stylesheet, apart from the one every page has: it says what a
 * printed page shows. basic/setup.html is its <link>, which the plugin puts
 * in the head of the setup's pages. */
async function setupSheet(root: string, dist: string): Promise<void> {
  const built = await Bun.build({
    entrypoints: [`${root}/src/styles/basic-setup.css`],
    outdir: `${dist}/assets`,
    naming: "[name]-[hash].[ext]",
    minify: true,
  });
  const sheet = built.outputs.find((file) => file.path.endsWith(".css"));
  if (sheet === undefined) throw new Error("the setup's stylesheet was not built");
  const name = sheet.path.slice(sheet.path.lastIndexOf("/") + 1);
  await Bun.write(`${dist}/basic/setup.html`, `<link rel="stylesheet" href="/assets/${name}">\n`);
}

export async function basicPages(root: string, dist: string): Promise<void> {
  await messages(root, dist);
  await setupSheet(root, dist);
}
