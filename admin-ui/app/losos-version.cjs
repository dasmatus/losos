/* The tag the tree is, for app.config.ts's version (backend/build.rs's
 * stamp_version reads the same file the same way; nix/version.nix's header
 * is the sync contract that keeps it). The helper is plain CommonJS
 * because the ways this file gets evaluated split at the package's ESM /
 * CommonJS seam: @expo/config transpiles app.config.ts itself, so an
 * ESM `import { readFileSync } from "node:fs"` at its top broke. One
 * .cjs in the root, beside metro.config.cjs, reads both ways: require()
 * from the transpiled config under node, and bun's own require from
 * ESM under the checkout and the nix build.
 *
 * Order mirrors build.rs: LOSOS_VERSION first (nix's losos-admin-ui
 * exports it — its source fileset is admin-ui/app alone, so the in-nix
 * config eval cannot walk ../nix), then nix/version.nix (the checkout's
 * own file), then the plain counter (a source checkout without nix/).
 */
const fs = require("node:fs");
const path = require("node:path");

/** build.rs's tag(): trim, strip quotes, prefix a bare semver with v. */
function tag(raw) {
  const trimmed = String(raw ?? "").trim().replace(/^"|"$/g, "").trim();
  if (trimmed === "") {
    return "0.1.0";
  }
  return /^[0-9]/.test(trimmed) ? `v${trimmed}` : trimmed;
}

function lososTag() {
  if (process.env.LOSOS_VERSION) {
    return tag(process.env.LOSOS_VERSION);
  }
  try {
    if (module.exports.__probeLog) console.error("[losos-version] dir=" + __dirname);
    // The app root is one directory under the repo root, so the nix tree is
    // one (version file) two further; backend/build.rs walks the same chain
    const text = fs.readFileSync(
      path.join(__dirname || process.cwd(), "..", "..", "nix", "version.nix"),
      "utf8",
    );
    // Skip `#` comment lines first: a comment that itself quotes a
    // spelling must not be read as the tag (build.rs does the same).
    const code = text
      .split("\n")
      .filter((line) => !line.trimStart().startsWith("#"))
      .join("\n");
    const start = code.indexOf('"');
    if (start !== -1) {
      const end = code.indexOf('"', start + 1);
      if (end !== -1) return tag(code.slice(start + 1, end));
    }
  } catch {
    // A source checkout that does not carry the nix tree.
  }
  return "0.1.0";
}

/** Expo's version field wants semver; the tag's display v stays for the
 * consumers that print it (losos --version, the boot menus). */
function lososSemver() {
  return lososTag().replace(/^v/, "");
}

module.exports = { tag, lososTag, lososSemver };
