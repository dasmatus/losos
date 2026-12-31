/* The release this tree is, for the LosOS app's builds: their workflows give
 * Tauri `-c '{"version":…}'` with what lososSemver answers.
 * LOSOS_VERSION comes first, then nix/version.nix, as in backend/build.rs.
 * With neither there is no answer: a made-up version would reach the app's
 * file. CommonJS, because the workflows read it with bun's require. */
const fs = require("node:fs");
const path = require("node:path");

/** build.rs's tag(): trim, strip quotes, prefix a bare semver with v. */
function tag(raw) {
  const trimmed = String(raw).trim().replace(/^"|"$/g, "").trim();
  if (trimmed === "") throw new Error("losos-version: the release has no name");
  return /^[0-9]/.test(trimmed) ? `v${trimmed}` : trimmed;
}

function lososTag() {
  if (process.env.LOSOS_VERSION) return tag(process.env.LOSOS_VERSION);
  const file = path.join(__dirname, "..", "..", "nix", "version.nix");
  // The one line that is only a string; the comments above it may quote.
  const line = fs.readFileSync(file, "utf8").match(/^"(.*)"\s*$/m);
  if (!line) throw new Error(`losos-version: ${file} names no release`);
  return tag(line[1]);
}

/** Tauri's version field wants semver; the tag's display v stays for the
 * consumers that print it (losos --version, the boot menus). */
function lososSemver() {
  return lososTag().replace(/^v/, "");
}

module.exports = { tag, lososTag, lososSemver };
