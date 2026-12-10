/* LosOS' admin web UI, built for web alone.
 *
 * The SPA under src/ is served as a static single-page app through Expo
 * Router's web route (src/app/index.web.tsx, react-dom tree untouched);
 * `bun run build:web` (`expo export --platform web`) makes it. The phone
 * and desktop app is the LosOS app in src-tauri (with src/native).
 */

// Plain JavaScript syntax on purpose: @expo/require-utils transpiles this file
// with the `typescript` package, whose 7.x native API no longer has
// `transpileModule`, and under Bun (the nix build) there is no
// node:module.stripTypeScriptTypes fallback. So no type annotation or
// `import type`, and CommonJS (the package is not "type": "module") because
// the module-syntax retry cannot strip types either.
const { lososSemver } = require("./losos-version.cjs");

const config = {
  name: "LosOS",
  slug: "losos",
  // The tag the tree is, not a counter anyone bumps. Resolution mirrors
  // backend/build.rs's stamp_version exactly — LOSOS_VERSION first (nix's
  // losos-admin-ui package exports it, because this fileset is
  // admin-ui/app alone and its nix build cannot walk ../nix), then
  // nix/version.nix, then the plain counter escape. Expo's version field
  // wants semver, so a leading v (the `losos --version` word) is not
  // included.
  version: lososSemver(),
  scheme: "losos",
  web: {
    // Metro on web, one bundler, one Babel config, one dependency set
    // (react-native-web + react-dom). "single" is the SPA shape the vhost
    // serves: one document, the hashed bundle, history routing in the
    // browser (the pages are client-rendered; nobody cites a pane URL).
    // The per-route static prerender (output "static") wants expo's SSR
    // pass, whose node-env evalMetro pass the two react-dom tree entries
    // (created with a Service worker flag) can't sit through — the follow
    // ups for it sit in the loader twins' notes.
    bundler: "metro",
    output: "single",
    // The brand salmon, downscaled for the tab (assets/images/.
    // favicon.png is salmon.png box-filtered to 48x48).
    favicon: "./assets/images/favicon.png",
  },
  plugins: [
    "expo-router",
  ],
  experiments: {
    typedRoutes: false,
  },
};

module.exports = config;
