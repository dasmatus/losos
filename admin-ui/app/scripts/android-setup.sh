#!/usr/bin/env bash
# One-time host setup for Android emulation, to test the LosOS app
# (src-tauri) on an emulator. Idempotent: installed packages, the AVD and
# the Rust targets are left alone on a re-run.
#
# It installs Google's official SDK into $ANDROID_HOME (default
# ~/Android/Sdk): platform-tools, the emulator, the API 37 platform and
# build-tools, a google_apis x86_64 system image and the NDK, then creates
# the AVD and adds the Rust Android targets. It does not generate the
# Android project (src-tauri/gen/android is committed; see README.md) and
# does not build the app.
#
# The pins track the Tauri CLI in ../../.github/workflows/native-app.yml
# (@tauri-apps/cli@2.13.0): its Android template builds against
# compile/target SDK 37 and NDK 29.0.13846066. Bump them together when the
# CLI version changes.
#
# Needs a JDK 17+: with mise, `mise use --global java@17`; otherwise set
# JAVA_HOME to any JDK 17+ (or install the distro `jdk17` package).
set -euo pipefail

ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
NDK_VERSION="29.0.13846066"
PLATFORM_PACKAGE="platforms/android-37.0"
BUILD_TOOLS_PACKAGE="build-tools/37.0.0"
IMAGE_PACKAGE="system-images/android-37.0/google_apis/x86_64"
AVD_NAME="${LOSOS_ANDROID_AVD:-losos}"
AVD_DEVICE="${LOSOS_ANDROID_DEVICE:-pixel_10}"
CMDLINE_TOOLS_ZIP="commandlinetools-linux-17093898_latest.zip"
export ANDROID_HOME

# --- JDK 17+ -------------------------------------------------------------
if [ -n "${JAVA_HOME:-}" ] && [ -x "${JAVA_HOME:-}/bin/java" ]; then
  :
elif command -v mise >/dev/null 2>&1 && mise where java@17 >/dev/null 2>&1; then
  JAVA_HOME="$(mise where java@17)"
  export JAVA_HOME
elif command -v java >/dev/null 2>&1; then
  JAVA_HOME="$(dirname "$(dirname "$(readlink -f "$(command -v java)")")")"
  export JAVA_HOME
else
  echo "android-setup: no JDK 17+ found. Install one first, e.g.:" >&2
  echo "  mise use --global java@17        # or: sudo pacman -S jdk17-openjdk" >&2
  echo "then re-run this script." >&2
  exit 1
fi
java_version="$("$JAVA_HOME/bin/java" -version 2>&1 | head -n 1 | sed -E 's/.*version "([0-9]+).*/\1/')"
if [ "${java_version:-0}" -lt 17 ]; then
  echo "android-setup: JAVA_HOME=$JAVA_HOME is Java ${java_version:-unknown}, need 17+" >&2
  exit 1
fi

# --- SDK command-line tools ----------------------------------------------
ANDROID_CLI="$ANDROID_HOME/cmdline-tools/latest/bin/android"
if [ ! -x "$ANDROID_CLI" ]; then
  echo "android-setup: downloading $CMDLINE_TOOLS_ZIP into $ANDROID_HOME"
  dl="$ANDROID_HOME/.downloads"
  mkdir -p "$dl" "$ANDROID_HOME/cmdline-tools"
  curl -fL -o "$dl/cmdline-tools.zip" \
    "https://dl.google.com/android/repository/$CMDLINE_TOOLS_ZIP"
  rm -rf "$dl/extract" "$ANDROID_HOME/cmdline-tools/latest"
  mkdir -p "$dl/extract"
  unzip -q "$dl/cmdline-tools.zip" -d "$dl/extract"
  mv "$dl/extract/cmdline-tools" "$ANDROID_HOME/cmdline-tools/latest"
  rm -rf "$dl"
fi

# --- SDK packages ----------------------------------------------------------
# The current cmdline-tools' sdkmanager is a shim over the `android` CLI;
# use the CLI directly where it exists, else sdkmanager (whose package
# paths separate segments with ';' instead of '/').
echo "android-setup: installing SDK packages (a few GB on first run)"
if [ -x "$ANDROID_CLI" ]; then
  "$ANDROID_CLI" --sdk="$ANDROID_HOME" sdk install \
    platform-tools emulator "$BUILD_TOOLS_PACKAGE" "$PLATFORM_PACKAGE" \
    "$IMAGE_PACKAGE" "ndk/$NDK_VERSION"
else
  SDKMANAGER="$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager"
  yes | "$SDKMANAGER" --sdk_root="$ANDROID_HOME" --licenses >/dev/null 2>&1 || true
  pkg() { printf '%s' "$1" | tr '/' ';'; }
  "$SDKMANAGER" --sdk_root="$ANDROID_HOME" \
    platform-tools emulator "$(pkg "$BUILD_TOOLS_PACKAGE")" \
    "$(pkg "$PLATFORM_PACKAGE")" "$(pkg "$IMAGE_PACKAGE")" \
    "$(pkg "ndk/$NDK_VERSION")"
fi

# --- Rust Android targets --------------------------------------------------
if command -v rustup >/dev/null 2>&1; then
  rustup target add aarch64-linux-android armv7-linux-androideabi \
    i686-linux-android x86_64-linux-android
else
  echo "android-setup: rustup not on PATH, skipping Rust Android targets" >&2
fi

# --- Emulator AVD ------------------------------------------------------------
AVDMANAGER="$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager"
if "$AVDMANAGER" list avd 2>/dev/null | grep -q "^Name: ${AVD_NAME}\$"; then
  echo "android-setup: AVD '$AVD_NAME' already exists, leaving it alone"
else
  echo "android-setup: creating AVD '$AVD_NAME' ($AVD_DEVICE, $IMAGE_PACKAGE)"
  "$AVDMANAGER" create avd -n "$AVD_NAME" \
    -k "$(printf '%s' "$IMAGE_PACKAGE" | tr '/' ';')" -d "$AVD_DEVICE"
fi

# --- Accelerator check -------------------------------------------------------
if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
  :
else
  echo "android-setup: /dev/kvm is not writable by $USER: the emulator will" >&2
  echo "run without acceleration (very slow). Fix with:" >&2
  echo "  sudo usermod -aG kvm $USER   # then re-login; or run via: newgrp kvm" >&2
fi

cat <<EOF

android-setup: done. Add these to your shell profile (or export them):

  export ANDROID_HOME="$ANDROID_HOME"
  export NDK_HOME="$ANDROID_HOME/ndk/$NDK_VERSION"
  export PATH="\$ANDROID_HOME/platform-tools:\$ANDROID_HOME/emulator:\$ANDROID_HOME/cmdline-tools/latest/bin:\$PATH"

Boot the emulator with:  emulator -avd $AVD_NAME
EOF
