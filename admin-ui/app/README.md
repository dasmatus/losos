# LosOS admin UI — one Expo project

One front-end codebase, two targets: this folder is the box's admin web UI
(the SPA — the DOM tree of pages under `src/`, react-router, the pages'
editors, the same styles) **and** the box-in-a-phone's Expo app (the
terminal client's panes on iOS and Android, the code the separate
`admin-ui/companion` project carried before it was merged away).

`src/app` is the Expo Router tree, so Metro builds both from one graph:

- **Web** — `src/app/index.web.tsx` mounts the SPA itself (src/App.tsx and
  the pages under it unchanged: react-router-dom, @base-ui, codemirror,
  radix — all DOM libraries, and the `.web.tsx`/`.native.tsx` suffixes are
  what keep either side out of the other's bundle). The browser build is
  the static output of Expo, replacing Bun's own bundler output:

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

- **Native (iOS/Android)** — `src/app/(mobile)` is the phone tree: the
  connect + dashboard shell and one route per pane, so a pane is a deep
  link (`losos:///<pane>`, the app.config.ts scheme). Sources live under
  `src/mobile` (panes, screens, components, theme), shared API under
  `src/api`, the box config store under `src/store` — the companion's
  trees, imported by their old-relative paths after their folders moved.
- **Metadata** — `app.config.ts` is one manifest for both targets. The web
  stanza (Metro, `output: "static"`) and the native metadata (the
  companion's bundle ids `us.dasmat.losos.companion`, the salmon icon, the
  Bonjour paperwork written by `plugins/with-losos-discovery.js`) came
  from the two projects; `extra.lososServiceType` names the DNS-SD type
  `src/api/discovery.ts` browses.

Palette: `src/mobile/theme/tokens.gen.ts` is generated from
`src/styles/tokens.css` — the admin front ends' one palette — by
`scripts/gen-tokens.ts` (`bun run tokens`; run it after any tokens.css
change, the parser fails on a slot that stops existing).

## Build

Needs Node and [Bun](https://bun.sh) (the repo standard; deps are
bun-managed), plus Android Studio / Xcode for the native shells. Expo Go
cannot run the native targets — the mDNS browse and the box's TLS trust
live in native code the Go runtime does not ship — so the workflow is
prebuild plus a development client
([the docs' two routes][1]), with `android/` and `ios/` kept out
of git (CNG): `npx expo prebuild --clean` writes them the first time and
again only when a native dependency or a config plugin changes; `eas.json`
is the profiles file, and it carries no credentials — the CI token is the
repo secret `EXPO_TOKEN`, an `eas login` stays on the developer.

```sh
bun install
bun run tokens          # regenerate src/mobile/theme/tokens.gen.ts
npx expo prebuild --clean   # writes android/ and ios/, first time and
                            # after any native-side change only
```

**With Expo's services (the cloud route):** EAS builds the development
client on its workers — no Android SDK or macOS on this machine — and
`npx expo start` then feeds it running JS from this checkout:

```sh
eas build --platform android --profile development   # CI runs
                                                     # --platform all
bun run start        # expo start --dev-client; the launcher lists
                     # this project, and "open" boots the panes
```

The launcher screen the profile builds lists the dev server and its
deep links; a fresh install signs up under this project's name the first
launch (the docs' [development builds][1] third step). CI's
`expo-eas` job runs the same shape over both targets in one submission
(`eas build --platform all --profile development --non-interactive
--no-wait`), gated on the repo secret EXPO_TOKEN; without it the job
prints its skip notice and exits 0.

**Or on the local machine (the plain route):** Android Studio/Xcode
make the debug build locally, same launcher story:

```sh
bun run android      # npx expo run:android (or: bun run ios)
```

A local simulator build for iOS through EAS (`ios.simulator` in the
development profile) needs only Apple's tooling, not the paid account;
the same-account device build is the TODO eas.json's comment carries.

```sh
bun run web          # expo start --web, the SPA under Metro
```

[1]: https://docs.expo.dev/develop/development-builds/introduction/

## TV

The admin page is the television. When the browser looks like a set, or
TV layout is On (Appearance in the person menu; `src/lib/tv.ts`), the
shell is the 10-foot view in `src/tv/`: the whole window, overscan
margins, large type, and a focus ring the arrow keys move. Auto is the
usual choice. The first-run wizard is unchanged. The native targets
below are the phone app built for a television, a separate tree.

The phone app is no longer built for Apple TV or Android TV: the
10-foot view above is the television. The `react-native` dependency is
still the [React Native TV fork][2] (`react-native-tvos@0.81.5-2`, which
is source-compatible with core 0.81) until the Expo app itself goes, in
favour of the Tauri app (`src-tauri/`, `src/native/`); `Platform.isTV`
checks in `src/mobile/` stay inert until then.

[2]: https://github.com/react-native-tvos/react-native-tvos

## The LosOS app (Tauri)

`src/native` (frontend, Bun-bundled from `native.html` by
`scripts/build-native.ts` into `dist-native/`) and `src-tauri` (the Tauri 2
shell) are the LosOS app: a small companion for people who want their box
to sync while they work in the app. People who only want offline use get
the web UI as a PWA instead.

Everything between the app and the box (finding boxes on the network,
the certificate check, LosOS Login, calls, sign-out) is the `losos` crate's
`losos::app` API, compiled into the app as a Rust library
(`losos = { path = "../../tui" }`). The app never starts the `losos`
binary or a shell, so it works where no separate process can be launched
(iOS, Android, sandboxed macOS or Windows Store installs), and nobody
needs a terminal. The crate builds as a `staticlib`/`cdylib` so Tauri's
mobile targets can link it. The webview never holds a token.

On Apple platforms the app draws Opaline components, styled with the web
UI's own tokens (`src/styles/tokens.css`); elsewhere it draws the web UI's
`components/ui` set. The Liquid Glass level is kept on the device. On
Apple it follows the system: Apple publishes no API for its system-wide
Liquid Glass level, so the app follows Reduce Transparency (no blur when
it is on), and the in-app slider is an optional on-device override.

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

## Skia

`@shopify/react-native-skia@2.2.12` (the version Expo SDK 54 pins in
its `bundledNativeModules`) is in dependencies so canvases can be
drawn without reaching for the deps file first. It is not imported
anywhere yet: nothing in the SPA needs a GPU canvas this page does not
already have (the lab's wasm renderers own that lane), so the package
sits ready for the first pane that does. Its Reanimated/worklets peers
are optional and deliberately left out — the native targets keep
`newArchEnabled: false` (expo-build-properties above) for the old
architecture modules the panes carry, and Reanimated 4 is a new
architecture package.

Typecheck stays `bun run typecheck` (tsc --noEmit, one tsconfig for both
targets). The admin browser tests are `bun run test:browser`.
