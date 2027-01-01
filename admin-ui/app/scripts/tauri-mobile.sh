#!/usr/bin/env bash
# The LosOS app's phone projects are generated (`tauri android|ios init`),
# never committed, so what the Expo config plugins wrote is patched in
# here: Android's permissions for the mDNS browse, cleartext for a box on
# plain http, the release signing read from the environment only, and the
# app's own icons (src-tauri/icons/android and ios, made by make.py) in
# place of the template's.
# Run from admin-ui/app, after init. Idempotent.
set -euo pipefail

if [[ $# -ne 1 ]]; then
  printf 'usage: %s <android|ios>\n' "$0" >&2
  exit 2
fi

platform="$1"

case "$platform" in
  android)
    manifest="src-tauri/gen/android/app/src/main/AndroidManifest.xml"
    build_gradle="src-tauri/gen/android/app/build.gradle.kts"

    if [[ ! -f "$manifest" ]]; then
      printf 'no generated Android manifest at %s; run tauri android init first\n' "$manifest" >&2
      exit 1
    fi

    python3 - "$manifest" <<'PY'
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
original = text

permissions = [
    "android.permission.INTERNET",
    "android.permission.ACCESS_NETWORK_STATE",
    "android.permission.ACCESS_WIFI_STATE",
    "android.permission.CHANGE_WIFI_MULTICAST_STATE",
    "android.permission.FOREGROUND_SERVICE",
    "android.permission.FOREGROUND_SERVICE_DATA_SYNC",
    "android.permission.FOREGROUND_SERVICE_SPECIAL_USE",
    "android.permission.POST_NOTIFICATIONS",
]

def has_permission(name, body):
    pattern = rf'<uses-permission\b[^>]*\bandroid:name="{re.escape(name)}"[^>]*>'
    return re.search(pattern, body) is not None

missing = [name for name in permissions if not has_permission(name, text)]

if missing:
    app = re.search(r"(?m)^([ \t]*)<application\b", text)
    if app is None:
        raise SystemExit(f"{path}: no <application> element")
    indent = app.group(1)
    block = "".join(
        f'{indent}<uses-permission android:name="{name}" />\n' for name in missing
    )
    text = text[: app.start()] + block + text[app.start() :]

app_tag = re.search(r"<application\b[^>]*>", text)
if app_tag is None:
    raise SystemExit(f"{path}: no <application> element")

tag = app_tag.group(0)
cleartext = re.compile(
    r"""\bandroid:usesCleartextTraffic\s*=\s*(["']).*?\1""", re.DOTALL
)
if cleartext.search(tag):
    new_tag = cleartext.sub('android:usesCleartextTraffic="true"', tag, count=1)
elif tag.endswith("/>"):
    new_tag = tag[:-2].rstrip() + ' android:usesCleartextTraffic="true" />'
else:
    new_tag = tag[:-1].rstrip() + ' android:usesCleartextTraffic="true">'

if new_tag != tag:
    text = text[: app_tag.start()] + new_tag + text[app_tag.end() :]

app_tag = re.search(r"<application\b[^>]*>", text)
tag = app_tag.group(0)
if "android:roundIcon" not in tag:
    new_tag = tag.replace(
        'android:icon="@mipmap/ic_launcher"',
        'android:icon="@mipmap/ic_launcher"\n        android:roundIcon="@mipmap/ic_launcher_round"',
        1,
    )
    text = text[: app_tag.start()] + new_tag + text[app_tag.end() :]

# The sync service and the documents provider (src-tauri/mobile/android).
if ".LososFiles" not in text:
    parts = Path("src-tauri/mobile/android/manifest.xml").read_text(encoding="utf-8")
    text = text.replace("</application>", parts + "    </application>", 1)

if text != original:
    path.write_text(text, encoding="utf-8")
PY

    cp -R src-tauri/icons/android/. src-tauri/gen/android/app/src/main/res/
    cp -R src-tauri/mobile/android/res/. src-tauri/gen/android/app/src/main/res/
    cp src-tauri/mobile/android/*.kt src-tauri/gen/android/app/src/main/java/us/dasmat/losos/companion/

    if [[ -n "${LOSOS_RELEASE_STORE_FILE:-}" ]]; then
      if [[ ! -f "$build_gradle" ]]; then
        printf 'no generated Android build file at %s; run tauri android init first\n' "$build_gradle" >&2
        exit 1
      fi

      if ! grep -qF 'LOSOS_RELEASE_STORE_FILE' "$build_gradle"; then
        cat >> "$build_gradle" <<'KTS'

if (System.getenv("LOSOS_RELEASE_STORE_FILE") != null) {
    android {
        signingConfigs {
            create("release") {
                storeFile = file(System.getenv("LOSOS_RELEASE_STORE_FILE"))
                storePassword = System.getenv("LOSOS_RELEASE_STORE_PASSWORD")
                keyAlias = System.getenv("LOSOS_RELEASE_KEY_ALIAS")
                keyPassword = System.getenv("LOSOS_RELEASE_KEY_PASSWORD")
            }
        }
        buildTypes {
            getByName("release") {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }
}
KTS
      fi
    fi
    ;;
  ios)
    if [[ ! -d src-tauri/gen/apple ]]; then
      printf 'no generated iOS project at src-tauri/gen/apple; run tauri ios init first\n' >&2
      exit 1
    fi
    icons="src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset"
    rm -rf "$icons"
    mkdir -p "$icons"
    cp src-tauri/icons/ios/* "$icons/"
    # iOS wakes the app to sync (src-tauri/mobile/ios).
    main="$(find src-tauri/gen/apple/Sources -name main.mm -print -quit)"
    if ! grep -qF 'LososBackground' "$main"; then
      cat src-tauri/mobile/ios/sync.h src-tauri/mobile/ios/*.mm >> "$main"
    fi
    ;;
  *)
    printf 'unknown platform %s; expected android or ios\n' "$platform" >&2
    exit 2
    ;;
esac
