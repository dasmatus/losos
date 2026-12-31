/* The page's own part of the language servers (src/language-servers/): the
 * script of the frame they run in, and the code of each one's worker. Each
 * is one classic script at a fixed name: the frame is an opaque origin,
 * where a module script would be fetched in CORS mode, and a worker is
 * started from its text. */

/** The files under /language-servers/, by name. */
export async function languageServers(minify: boolean): Promise<Map<string, string>> {
  const names = ["frame", "rust", "script", "python"];
  const built = await Bun.build({
    entrypoints: names.map((name) => `${import.meta.dirname}/src/language-servers/${name}.ts`),
    target: "browser",
    format: "iife",
    minify: minify ? { whitespace: true, identifiers: true } : false,
  });
  return new Map(await Promise.all(built.outputs.map(async (file) => [file.path.replace(/^.*\//u, ""), await file.text()] as const)));
}

export async function writeLanguageServers(dist: string): Promise<void> {
  for (const [name, text] of await languageServers(true)) await Bun.write(`${dist}/language-servers/${name}`, text);
}
