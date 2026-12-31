#!/usr/bin/env bash
# The LosOS app for Linux as one AppImage that starts on a machine with
# nothing but glibc 2.36 or newer: no WebKitGTK, GTK, X11 libraries,
# fonts, GPU driver or libfuse2 needed.
#
# Tauri's bundler (linuxdeploy) leaves out the libraries on the AppImage
# project's excludelist (X11, fontconfig, freetype, harfbuzz, the GL
# stack) on the assumption that every desktop has them, and a desktop's
# own copies must win: its Mesa, for one, needs its own newer X11. So this
# script carries them in usr/lib/losos-lend, and appimage-hook.sh lends
# the app only the ones the machine lacks. Mesa's EGL with its software
# renderer sits in usr/lib/losos-mesa, used only on a machine with no GPU
# driver at all. glibc, libstdc++ and libgcc_s are never carried.
#
# The runtime is AppImage's static type2-runtime, pinned by hash: it needs
# no libfuse2, and extracts itself to run where FUSE is missing.
#
# Run from admin-ui/app on Debian 12 as root, with the packages appimage.yml's
# build job installs. The file starts on no glibc older than that, and carries
# that system's WebKitGTK, so it has to be one that still gets updates.
# LOSOS_BINARY is the static terminal client (.#losos-static), which the app
# installs on the person's computer.
# Usage: scripts/linux-appimage.sh OUT_FILE LOSOS_BINARY [TAURI_CONFIG_JSON]
set -euo pipefail

if [[ $# -lt 2 || $# -gt 3 ]]; then
  printf 'usage: %s OUT_FILE LOSOS_BINARY [TAURI_CONFIG_JSON]\n' "$0" >&2
  exit 2
fi
out="$(realpath -m "$1")"
losos="$(realpath "$2")"
config="${3:-}"
if readelf -d "$losos" | grep -q '(NEEDED)'; then
  echo "::error::$losos links a shared library; it must run on any Linux" >&2
  exit 1
fi

runtime_tag=20251108
runtime_sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

curl -fsSL --retry 3 -o "$work/runtime" \
  "https://github.com/AppImage/type2-runtime/releases/download/$runtime_tag/runtime-x86_64"
echo "$runtime_sha  $work/runtime" | sha256sum -c -

# linuxdeploy is itself an AppImage, and a container has no FUSE.
export APPIMAGE_EXTRACT_AND_RUN=1 LDAI_RUNTIME_FILE="$work/runtime"
# Cargo's own answer: the repo root's target/ since the one workspace, the
# crate's own on older tags.
target=$(cargo metadata --format-version 1 --no-deps --manifest-path src-tauri/Cargo.toml |
  grep -o '"target_directory":"[^"]*"' | cut -d'"' -f4)
# Tauri keeps an old AppDir and adds to it; start from an empty one.
rm -rf "$target/release/bundle/appimage"
args=(build --bundles appimage)
[[ -n "$config" ]] && args+=(-c "$config")
bun x @tauri-apps/cli@2.13.0 "${args[@]}" -- --locked

appdir="$target/release/bundle/appimage/LosOS.AppDir"
test -x "$appdir/AppRun.wrapped" || { echo "no AppDir at $appdir" >&2; exit 1; }
# Not in usr/bin, which AppRun puts on PATH: the app must install this one,
# not run it from a folder that goes when the app closes.
install -D -m 755 "$losos" "$appdir/usr/libexec/losos"
lend="$appdir/usr/lib/losos-lend"
mesa="$appdir/usr/lib/losos-mesa"
fonts="$appdir/usr/share/losos-fonts"
mkdir -p "$lend" "$mesa/dri" "$fonts"

# Sonames the host always has and that must be its own.
host_only='^(ld-linux-x86-64\.so\.2|libc\.so\.6|libm\.so\.6|libdl\.so\.2|libpthread\.so\.0|librt\.so\.1|libresolv\.so\.2|libutil\.so\.1|libanl\.so\.1|libnsl\.so\.1|libBrokenLocale\.so\.1|libstdc\+\+\.so\.6|libgcc_s\.so\.1)$'
# Mesa's own libraries: used only with the bundled software renderer.
mesa_only='^(libEGL_mesa|libGLX_mesa|libglapi|libLLVM|libgallium|libdrm_|libsensors|libelf|libedit|libz3)'

# Mesa's EGL and its software renderer, and a font with a fontconfig
# setup for a machine that has none.
multiarch=/usr/lib/x86_64-linux-gnu
cp -L "$multiarch/libEGL_mesa.so.0" "$multiarch/libGLX_mesa.so.0" "$mesa/"
cp -L "$multiarch/dri/swrast_dri.so" "$mesa/dri/"
printf '{"file_format_version":"1.0.0","ICD":{"library_path":"libEGL_mesa.so.0"}}\n' > "$mesa/50_mesa.json"
cp /usr/share/fonts/truetype/dejavu/DejaVuSans{,-Bold}.ttf "$fonts/"
cat > "$fonts/fonts.conf" <<'FONTS'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <dir prefix="relative">.</dir>
  <cachedir prefix="xdg">fontconfig</cachedir>
</fontconfig>
FONTS

# Every soname some ELF file in the AppDir needs, and the ones libepoxy
# opens by name at run time, which no ELF header lists.
needed() {
  printf '%s\n' libGLESv2.so.2 libOpenGL.so.0
  find "$appdir" -type f -print0 | while IFS= read -r -d '' f; do
    [[ "$(head -c4 "$f" | tr -d '\0')" == $'\x7fELF' ]] || continue
    readelf -d "$f" 2>/dev/null | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'
  done | sort -u
}

# Whether the AppDir already carries a soname.
carried() {
  [[ -n "$(find "$appdir" -name "$1" -print -quit)" ]]
}

# Copy what is missing until nothing is: each copy can need more.
while :; do
  added=0
  while IFS= read -r soname; do
    [[ "$soname" =~ $host_only ]] && continue
    carried "$soname" && continue
    path="$(ldconfig -p | awk -v s="$soname" '$1 == s && /x86-64/ && !p { p = $NF } END { print p }')"
    [[ -n "$path" ]] || { echo "::error::$soname is needed and not on the build machine" >&2; exit 1; }
    dest="$lend"
    [[ "$soname" =~ $mesa_only ]] && dest="$mesa"
    cp -L "$path" "$dest/$soname"
    echo "added $soname to ${dest#"$appdir"/}"
    added=1
  done < <(needed)
  [[ "$added" == 1 ]] || break
done

# AppRun sources each hook before it starts the app.
hook=apprun-hooks/losos-fallbacks.sh
cp "$(dirname "$0")/appimage-hook.sh" "$appdir/$hook"
grep -q "$hook" "$appdir/AppRun" || sed -i \
  "s|^exec \"\\\$this_dir\"/AppRun.wrapped|source \"\\\$this_dir\"/$hook\\n&|" "$appdir/AppRun"
grep -q "$hook" "$appdir/AppRun" || { echo "AppRun did not take the hook" >&2; exit 1; }

# An AppImage is the runtime followed by the AppDir as a squashfs.
mksquashfs "$appdir" "$work/fs" -root-owned -noappend -comp zstd -Xcompression-level 19 -quiet
mkdir -p "$(dirname "$out")"
cat "$work/runtime" "$work/fs" > "$out"
chmod 755 "$out"
ls -la "$out"
