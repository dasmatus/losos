/* The pixel field for LosOS Login's own page, built to one classic script
 * at dist/auth/field.js (src/components/pixel-field/standalone.ts says
 * why). losos-login serves it from this package at /auth/field.js
 * (modules/login.nix), with dist/backgrounds/pixels.svg as its still. */

export async function loginField(root: string, dist: string): Promise<void> {
  const result = await Bun.build({
    entrypoints: [`${root}/src/components/pixel-field/standalone.ts`],
    target: "browser",
    format: "iife",
    minify: true,
    throw: false,
  });
  if (!result.success) {
    for (const log of result.logs) console.error(log);
    throw new Error("bundling the sign-in page's pixel field failed");
  }
  await Bun.write(`${dist}/auth/field.js`, await result.outputs[0]!.text());
}
