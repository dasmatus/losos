# LosOS admin UI — Expo web

This folder is the box's admin web UI (the SPA — the DOM tree of pages
under `src/`, react-router, the pages' editors, the same styles). The
phone and desktop app is the LosOS app in `src-tauri` + `src/native`;
see [The LosOS app](#the-losos-app).

`src/app` is the Expo Router tree; only the web route remains:

- **Web** — `src/app/index.web.tsx` mounts the SPA itself (src/App.tsx and
  the pages under it unchanged: react-router-dom, @base-ui, codemirror,
  radix — all DOM libraries, and the `.web.tsx`/`.native.tsx` suffixes
  are what keep either side out of the other's bundle). The browser build
  is the static output of Expo, replacing Bun's own bundler output:

  ```sh
  bun run build:web   # expo export --platform web --output-dir dist
  ```

  What `bun build.ts` (`bun run build`) still makes is the auxiliary set,
  unchanged from a checkout: the guest/second pages' HTML files
  (chat, cloud, kb, git, wiki… `src/<page>/main.tsx` entries), the
  service worker, theme-boot.js, app-frame runtime, and dist/pages (the
  default pages the pages plugin serves an editor from). Those have a
  follow-up to land behind expo-router routes; until then the two outputs
  complement each other, and nix's losos-admin-ui buildPhase runs only the
  Expo one. Both write into `dist/`.
  On web `expo run`/`start` is `bun run web`; Metro serves through the
  same dev server.

## Build

Needs Node and [Bun](https://bun.sh) (the repo standard; deps are
bun-managed).

```sh
bun install
bun run web          # expo start --web, the SPA under Metro
```

## Phone and desktop

The phone and desktop app is the LosOS app in `src-tauri` + `src/native`.
See [The LosOS app](#the-losos-app).

## The LosOS app

`src/native` (frontend, Bun-bundled from `native.html` by
`scripts/build-native.ts` into `dist-native/`) and `src-tauri` (the app
shell) are the LosOS app: a small companion for people who want their box
to sync while they work in the app. People who only want offline use get
the web UI as a PWA instead.

Everything between the app and the box (finding boxes on the network,
the certificate check, LosOS Login, calls, sign-out) is the `losos` crate's
`losos::app` API, compiled into the app as a Rust library
(`losos = { path = "../../tui" }`). The app never starts the `losos`
binary or a shell, so it works where no separate process can be launched
(iOS, Android, sandboxed macOS or Windows Store installs), and nobody
needs a terminal. The crate builds as a `staticlib`/`cdylib` so the
app's mobile targets can link it. The webview never holds a token.

On Apple platforms the app draws Opaline components, styled with the web
UI's own tokens (`src/styles/tokens.css`); elsewhere it draws the web UI's
`components/ui` set. The Liquid Glass level is kept on the device. On
Apple it follows the system: Apple publishes no API for its system-wide
Liquid Glass level, so the app follows Reduce Transparency (no blur when
it is on), and the in-app slider is an optional on-device override.

## TV

The admin page is the television. When the browser looks like a set, or
TV layout is On (Appearance in the person menu; `src/lib/tv.ts`), the
shell is the 10-foot view in `src/tv/`: the whole window, overscan
margins, large type, and a focus ring the arrow keys move. Auto is the
usual choice. The first-run wizard is unchanged.

The phone app is no longer built for Apple TV or Android TV: the
10-foot view above is the television. The `react-native` dependency is
still the [React Native TV fork][2] (`react-native-tvos@0.81.5-2`, which
is source-compatible with core 0.81) for the web target; the LosOS app
(`src-tauri/`, `src/native/`) carries its own shells.

[2]: https://github.com/react-native-tvos/react-native-tvos

## Other native targets

Two out-of-tree React Native ports ride in devDependencies so their
versions are pinned in-tree, but they are not interchangeable with the
app's default `react-native` dependency:

- **Windows** — `react-native-windows@0.81.38`, the v0.81-stable release
  for this RN line. The [Windows guide][4] takes it from there
  (`npx react-native-windows-init` on a Windows machine). In this repo it
  remains an eject-time/native-shell target: no Windows desktop build can
  be compiled or run on Linux CI/runners without Windows tooling.
visionOS is no longer a target.

[4]: https://microsoft.github.io/react-native-windows/

Typecheck stays `bun run typecheck` (tsc --noEmit, one tsconfig for both
targets). The admin browser tests are `bun run test:browser`.
