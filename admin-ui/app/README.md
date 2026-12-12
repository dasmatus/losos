# LosOS admin UI

The box's admin web UI: one Bun-bundled single-page app. The DOM tree of
pages under `src/`, react-router, the pages' editors, the shared styles;
`build.ts` writes static files into `dist/`, which is the front nginx
vhost's document root. The LosOS app frontend shares this package; see
[The LosOS app](#the-losos-app) below.

## Build

Needs [Bun](https://bun.sh) (the repo standard; deps are bun-managed).

```sh
bun install
bun run build      # tsc twice + build.ts into dist/
bun run dev        # dev.ts on Bun.serve, hot reload; proxies APIs to a box
```

`bun run build` typechecks the sources and the build scripts, then runs
`bun build.ts`. `bun run dev` serves every page, with `LOSOS_API_ORIGIN`
naming the box to proxy APIs to.

`src/mobile/`, `src/app/(mobile)/`, the phone parts of `src/api/` and
`src/store/`, and `plugins/services.js` are the retired Expo phone
screens: not built or typechecked, kept only until the LosOS app has
ported them (`src/mobile/README.md`).

## TV

The admin page is the television. When the browser looks like a set, or
TV layout is On (Appearance in the person menu; `src/lib/tv.ts`), the
shell is the 10-foot view in `src/tv/`: the whole window, overscan
margins, large type, and a focus ring the arrow keys move. Auto is the
usual choice. The first-run wizard is unchanged.

The phone app is no longer built for Apple TV or Android TV: the
10-foot view above is the television.

## The LosOS app

`src/native` (frontend, Bun-bundled from `native.html` by
`scripts/build-native.ts` into `dist-native/`) and `src-tauri` (the
shell) are the LosOS app: a small companion for people who want their box
to sync while they work in the app. People who only want offline use get
the web UI as a PWA instead.

Everything between the app and the box (finding boxes on the network,
the certificate check, LosOS Login, calls, sign-out) is the `losos` crate's
`losos::app` API, compiled into the app as a Rust library
(`losos = { path = "../../tui" }`). The app never starts the `losos`
binary or a shell, so it works where no separate process can be launched
(iOS, Android, sandboxed macOS or Windows Store installs), and nobody
needs a terminal. The crate builds as a `staticlib`/`cdylib` so the app's
mobile targets can link it. The webview never holds a token.

On Apple platforms the app draws Opaline components, styled with the web
UI's own tokens (`src/styles/tokens.css`); elsewhere it draws the web UI's
`components/ui` set. The Liquid Glass level is kept on the device. On
Apple it follows the system: Apple publishes no API for its system-wide
Liquid Glass level, so the app follows Reduce Transparency (no blur when
it is on), and the in-app slider is an optional on-device override.

Typecheck is `bun run typecheck`. The admin browser tests are
`bun run test:browser`.

## Android emulation

The app can be tested on an Android emulator. One-time host setup
(official SDK in `~/Android/Sdk`, a `losos` AVD with the API 37
`google_apis` x86_64 image, and the Rust Android targets; needs a JDK
17+, e.g. `mise use --global java@17` or the distro `jdk17` package):

```sh
# from admin-ui/app; then export ANDROID_HOME and NDK_HOME as it prints
scripts/android-setup.sh
```

On Arch/Omarchy the emulator needs a writable `/dev/kvm`: if it is not,
add yourself to the `kvm` group and re-login (`sudo usermod -aG kvm
$USER`), or prefix the emulator command with `newgrp kvm`.

Boot the emulator, build a debug APK for it and install it (the CLI
version is the one `.github/workflows/native-app.yml` builds desktop
with; `beforeBuildCommand` bundles the frontend as usual):

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/29.0.13846066"
emulator -avd losos &            # add `newgrp kvm` before this if needed
adb wait-for-device
bunx @tauri-apps/cli@2.13.0 android build --target x86_64 --apk --debug
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

The `tauri` script in `package.json` is the same pinned CLI, and it is
load-bearing for Android: the generated Gradle Rust plugin builds the
library by shelling out to `bun tauri android android-studio-script`,
so that script must stay even though desktop CI calls `bunx` directly.

The generated Android project lives in `src-tauri/gen/android` and is
committed. Regenerate it only when bumping the Tauri CLI version:
`bunx @tauri-apps/cli@2.13.0 android init`.
