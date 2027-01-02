#!/usr/bin/env bash
# Builds the Flatpak repository for the newest published AppImage release. It
# verifies the .sha256, signs commits and the summary when the key is present,
# and writes the .flatpakrepo file next to the repository.

set -euo pipefail

OUT_INPUT=${1:?usage: build-flatpak.sh <out-dir>}
mkdir -p "$OUT_INPUT"
OUT=$(cd "$OUT_INPUT" && pwd)
PACKAGING=$(cd "$(dirname "$0")/.." && pwd)
ROOT=$(cd "$PACKAGING/../.." && pwd)
runtime=$(cat "$PACKAGING/flatpak/runtime-version")
BASE_URL=${SITE_URL:-https://losos.dasmat.us}
TMP_BASE=${RUNNER_TEMP:-${TMPDIR:-/tmp}}
WORK=$(mktemp -d "$TMP_BASE/losos-flatpak.XXXXXX")
gpg_home=""

cleanup() {
  if [ -n "$gpg_home" ] && [ -d "$gpg_home" ]; then
    gpgconf --homedir "$gpg_home" --kill all >/dev/null 2>&1 || true
  fi
  rm -rf "$WORK"
}
trap cleanup EXIT

selection="$WORK/selection.json"
bun "$ROOT/packaging/app-repos/scripts/select-assets.ts" flatpak > "$selection"
if [ "$(jq -r '.found' "$selection")" != "true" ]; then
  echo "::notice::no published release carries losos-app-linux-x86_64-<tag>.AppImage; keeping the previously published Flatpak repo"
  printf '{"produced":false}\n' > "$OUT/status.json"
  exit 0
fi

tag=$(jq -r '.tag' "$selection")
image_name=$(jq -r '.image.name' "$selection")
image_url=$(jq -r '.image.url' "$selection")
checksum_name=$(jq -r '.checksum.name // empty' "$selection")
checksum_url=$(jq -r '.checksum.url // empty' "$selection")
if [ -z "$checksum_name" ] || [ -z "$checksum_url" ]; then
  echo "::error::${tag} has ${image_name} but no ${image_name}.sha256; refusing an unverified build" >&2
  exit 1
fi

downloads="$WORK/downloads"
mkdir -p "$downloads"
curl -fsSL --retry 3 --retry-delay 2 -o "$downloads/$image_name" "$image_url"
curl -fsSL --retry 3 --retry-delay 2 -o "$downloads/$checksum_name" "$checksum_url"
expected=$(cut -d' ' -f1 "$downloads/$checksum_name" | tr -d '\r' | tr '[:upper:]' '[:lower:]')
actual=$(sha256sum "$downloads/$image_name" | cut -d' ' -f1)
if [ "$expected" != "$actual" ]; then
  echo "::error::checksum mismatch for ${image_name}" >&2
  exit 1
fi
chmod +x "$downloads/$image_name"
(cd "$downloads" && "./$image_name" --appimage-extract >/dev/null)

build="$WORK/build"
flatpak build-init "$build" us.dasmat.losos.companion \
  "org.freedesktop.Sdk//$runtime" "org.freedesktop.Platform//$runtime" stable
mkdir -p "$build/files/bin" "$build/files/share/applications" \
  "$build/files/share/metainfo" "$build/files/share/icons/hicolor" "$build/files/libexec"
mv "$downloads/squashfs-root" "$build/files/appimage"
# The hook of v0.9.1 and older misses the runtime's GPU driver and draws on the CPU.
install -m 644 "$ROOT/admin-ui/app/scripts/appimage-hook.sh" \
  "$build/files/appimage/apprun-hooks/losos-fallbacks.sh"
# The app does not use the terminal client in a Flatpak (sandbox.rs).
rm -f "$build/files/appimage/usr/libexec/losos"
install -m 755 "$PACKAGING/flatpak/losos-app" "$build/files/bin/losos-app"
# The runtime has libsecret but not its command, and without it no token is kept.
install -m 755 "$(command -v secret-tool)" "$build/files/libexec/secret-tool"
install -m 755 "$PACKAGING/flatpak/secret-tool" "$build/files/bin/secret-tool"
install -m 644 "$PACKAGING/flatpak/us.dasmat.losos.companion.desktop" \
  "$build/files/share/applications/us.dasmat.losos.companion.desktop"
install -m 644 "$PACKAGING/flatpak/us.dasmat.losos.companion.metainfo.xml" \
  "$build/files/share/metainfo/us.dasmat.losos.companion.metainfo.xml"
# The sizes depend on the release: v0.8.0 has its 512 px icon as 256x256@2.
shopt -s failglob
for icon in "$build/files/appimage/usr/share/icons/hicolor"/*/apps/losos-app.png; do
  size=$(basename "$(dirname "$(dirname "$icon")")")
  [ "$size" != "256x256@2" ] || size=512x512
  install -D -m 644 "$icon" \
    "$build/files/share/icons/hicolor/$size/apps/us.dasmat.losos.companion.png"
done
shopt -u failglob
# An app older than sandbox.rs keeps its files all over the home folder.
sandbox="https://raw.githubusercontent.com/${GITHUB_REPOSITORY:-dasmatus/losos}/$tag/admin-ui/app/src-tauri/src/sandbox.rs"
case $(curl -sSL --retry 3 -o /dev/null -w '%{http_code}' "$sandbox") in
  200) folders=("--filesystem=~/LosOS boxes:create" --filesystem=xdg-download) ;;
  404) folders=(--filesystem=home) ;;
  *) echo "::error::cannot tell which folders the app of ${tag} needs" >&2; exit 1 ;;
esac
flatpak build-finish "$build" --command=losos-app --share=network --share=ipc \
  --socket=wayland --socket=fallback-x11 --socket=pulseaudio --device=dri \
  --talk-name=org.freedesktop.secrets \
  --talk-name=org.kde.StatusNotifierWatcher "${folders[@]}"
# A runtime that moves its GPU driver must fail here, not make the app slow.
# shellcheck disable=SC2016
flatpak build --with-appdir "$build" bash -c '
  export APPDIR=/app/appimage
  source "$APPDIR/apprun-hooks/losos-fallbacks.sh"
  [ -z "${LIBGL_ALWAYS_SOFTWARE:-}" ]' || {
  echo "::error::the app finds no GPU driver in runtime ${runtime}" >&2
  exit 1
}
mkdir -p "$build/files/share/app-info/xmls" "$build/files/share/app-info/icons/flatpak"
appstreamcli compose --no-net --prefix=/ --result-root="$build/files" \
  --data-dir="$build/files/share/app-info/xmls" \
  --icons-dir="$build/files/share/app-info/icons/flatpak" \
  --origin=us.dasmat.losos.companion --components=us.dasmat.losos.companion "$build/files"

signed=false
key_id=""
gpgkey=""
if [ -n "${FLATPAK_GPG_PRIVATE_KEY:-}" ]; then
  signed=true
  gpg_home="$WORK/gnupg"
  mkdir -m 700 "$gpg_home"
  cat > "$gpg_home/gpg-agent.conf" <<'EOF'
allow-preset-passphrase
default-cache-ttl 600
max-cache-ttl 600
EOF
  key_file="$WORK/gpg-key"
  if printf '%s\n' "$FLATPAK_GPG_PRIVATE_KEY" | grep -q 'BEGIN PGP PRIVATE KEY BLOCK'; then
    printf '%s\n' "$FLATPAK_GPG_PRIVATE_KEY" > "$key_file"
  else
    printf '%s' "$FLATPAK_GPG_PRIVATE_KEY" | base64 -d > "$key_file"
  fi
  gpg --homedir "$gpg_home" --batch --import "$key_file" >/dev/null 2>&1
  key_id=$(gpg --homedir "$gpg_home" --batch --with-colons --list-secret-keys \
    | awk -F: '$1 == "fpr" { print $10; exit }')
  if [ -z "$key_id" ]; then
    echo "::error::FLATPAK_GPG_PRIVATE_KEY imported no secret key" >&2
    exit 1
  fi
  if [ -n "${FLATPAK_GPG_PASSPHRASE:-}" ]; then
    keygrip=$(gpg --homedir "$gpg_home" --batch --with-colons --list-secret-keys "$key_id" \
      | awk -F: '$1 == "grp" { print $10; exit }')
    preset=$(command -v gpg-preset-passphrase || true)
    if [ -z "$preset" ]; then
      for candidate in /usr/lib/gnupg/gpg-preset-passphrase /usr/libexec/gpg-preset-passphrase; do
        if [ -x "$candidate" ]; then
          preset=$candidate
          break
        fi
      done
    fi
    if [ -z "$preset" ]; then
      echo "::error::gpg-preset-passphrase is needed for a passphrase-protected key" >&2
      exit 1
    fi
    printf '%s' "$FLATPAK_GPG_PASSPHRASE" | GNUPGHOME="$gpg_home" "$preset" --preset "$keygrip"
  fi
  gpgkey=$(gpg --homedir "$gpg_home" --batch --export "$key_id" | base64 -w0)
  echo "Flatpak repo signed with key $key_id"
else
  echo "::notice::FLATPAK_GPG_PRIVATE_KEY is not set; publishing an unsigned Flatpak repo. Add the secret to the flatpak environment for a verifiable remote."
fi

rm -rf "$OUT/flatpak"
repo="$OUT/flatpak/repo"
mkdir -p "$repo"
export_args=(--arch=x86_64 --update-appstream
  --subject="LosOS app ${tag#v}"
  --body="The LosOS app for Linux, built from ${image_name} (sha256 ${expected}).")
update_args=(--title="LosOS app" --comment="The LosOS app for Linux"
  --homepage="$BASE_URL/"
  --description="The LosOS app for Linux, from the project's published AppImage releases.")
if [ "$signed" = true ]; then
  export_args+=(--gpg-sign="$key_id" --gpg-homedir="$gpg_home")
  update_args+=(--gpg-sign="$key_id" --gpg-homedir="$gpg_home")
fi
flatpak build-export "${export_args[@]}" "$repo" "$build" stable
flatpak build-update-repo "${update_args[@]}" "$repo"
bash "$ROOT/packaging/app-repos/scripts/mirror-flatpak-runtime.sh" \
  "$repo" "$key_id" "$gpg_home"
flatpak build-update-repo "${update_args[@]}" "$repo"
rm -f "$repo/.lock"
rm -rf "$repo/tmp"
bun "$ROOT/packaging/app-repos/scripts/flatpakrepo.ts" \
  "$OUT/flatpak/losos.flatpakrepo" "$BASE_URL" "$gpgkey"
if [ "$signed" = true ]; then
  printf '%s\n' "$key_id" > "$OUT/flatpak/fingerprint.txt"
fi
jq -n --argjson signed "$signed" --arg tag "$tag" \
  '{produced: true, signed: $signed, tag: $tag}' > "$OUT/status.json"
