#!/usr/bin/env bash
# Builds an F-Droid repository from every published release APK. Signs and
# publishes the index when all FDROID_* secrets are present. Without them it
# still downloads, verifies and builds the repo to check the build, but marks
# it not produced so nothing unsigned is published.

set -euo pipefail

OUT_INPUT=${1:?usage: build-fdroid.sh <out-dir>}
mkdir -p "$OUT_INPUT"
OUT=$(cd "$OUT_INPUT" && pwd)
PACKAGING=$(cd "$(dirname "$0")/.." && pwd)
ROOT=$(cd "$PACKAGING/../.." && pwd)
BASE_URL=${SITE_URL:-https://losos.dasmat.us}
TMP_BASE=${RUNNER_TEMP:-${TMPDIR:-/tmp}}
WORK=$(mktemp -d "$TMP_BASE/losos-fdroid.XXXXXX")

cleanup() {
  rm -rf "$WORK"
}
trap cleanup EXIT

selection="$WORK/selection.json"
bun "$ROOT/packaging/app-repos/scripts/select-assets.ts" android > "$selection"
if [ "$(jq -r '.found' "$selection")" != "true" ]; then
  echo "::notice::no published release carries losos-android-<tag>.apk; keeping the previously published F-Droid repo"
  printf '{"produced":false}\n' > "$OUT/status.json"
  exit 0
fi

fwork="$WORK/fdroid"
mkdir -p "$fwork/metadata" "$fwork/repo"
cp "$PACKAGING/fdroid/us.dasmat.losos.companion.yml" "$fwork/metadata/"

count=0
while IFS= read -r row; do
  tag=$(jq -r '.tag' <<< "$row")
  apk_name=$(jq -r '.apk.name' <<< "$row")
  apk_url=$(jq -r '.apk.url' <<< "$row")
  checksum_name=$(jq -r '.checksum.name // empty' <<< "$row")
  checksum_url=$(jq -r '.checksum.url // empty' <<< "$row")
  if [ -z "$checksum_name" ] || [ -z "$checksum_url" ]; then
    echo "::error::${tag} has ${apk_name} but no ${apk_name}.sha256; refusing an unverified build" >&2
    exit 1
  fi
  curl -fsSL --retry 3 --retry-delay 2 -o "$fwork/repo/$apk_name" "$apk_url"
  curl -fsSL --retry 3 --retry-delay 2 -o "$WORK/$checksum_name" "$checksum_url"
  expected=$(cut -d' ' -f1 "$WORK/$checksum_name" | tr -d '\r' | tr '[:upper:]' '[:lower:]')
  actual=$(sha256sum "$fwork/repo/$apk_name" | cut -d' ' -f1)
  if [ "$expected" != "$actual" ]; then
    echo "::error::checksum mismatch for ${apk_name}" >&2
    exit 1
  fi
  count=$((count + 1))
done < <(jq -c '.releases[]' "$selection")
echo "downloaded and verified ${count} APK release(s)"

signed=false
publishable=true
missing=()
for name in FDROID_KEYSTORE_BASE64 FDROID_KEYSTORE_PASSWORD FDROID_KEY_ALIAS FDROID_KEY_PASSWORD; do
  if [ -z "${!name:-}" ]; then
    missing+=("$name")
  fi
done

if [ "${#missing[@]}" -eq 0 ]; then
  signed=true
  keystore="$WORK/fdroid-keystore"
  printf '%s' "$FDROID_KEYSTORE_BASE64" | base64 -d > "$keystore"
  magic=$(head -c4 "$keystore" | od -An -tx1 | tr -d ' \n')
  if [ "$magic" = "feedfeed" ]; then
    keystore="$WORK/fdroid-keystore.jks"
  else
    keystore="$WORK/fdroid-keystore.p12"
  fi
  mv "$WORK/fdroid-keystore" "$keystore"
  kspass=$FDROID_KEYSTORE_PASSWORD
  keypass=$FDROID_KEY_PASSWORD
  alias=$FDROID_KEY_ALIAS
elif [ "${#missing[@]}" -eq 4 ]; then
  publishable=false
  keystore="$WORK/ephemeral.p12"
  kspass=$(openssl rand -hex 24)
  keypass=$kspass
  alias=fdroid
  keytool -genkeypair -keystore "$keystore" -storetype PKCS12 \
    -storepass "$kspass" -alias "$alias" -keyalg RSA -keysize 2048 \
    -validity 1 -dname "CN=LosOS preview" -keypass "$keypass" >/dev/null 2>&1
else
  echo "::error::incomplete F-Droid signing secrets, missing: ${missing[*]}" >&2
  exit 1
fi

(
  umask 077
  FDROID_KEYSTORE_PATH="$keystore" \
  FDROID_KEYSTORE_PASSWORD="$kspass" \
  FDROID_KEY_ALIAS="$alias" \
  FDROID_KEY_PASSWORD="$keypass" \
  FDROID_REPO_URL="$BASE_URL/fdroid/repo" \
  bun "$ROOT/packaging/app-repos/scripts/fdroid-config.ts" "$fwork/config.yml"
)
chmod 600 "$fwork/config.yml"

icon="$ROOT/admin-ui/app/src-tauri/icons/icon.png"
app_icon="$ROOT/admin-ui/app/src-tauri/icons/android/mipmap-xxxhdpi/ic_launcher.png"
mkdir -p "$fwork/repo/icons" "$fwork/metadata/us.dasmat.losos.companion/en-US"
install -m 644 "$icon" "$fwork/icon.png"
install -m 644 "$icon" "$fwork/repo/icons/icon.png"
install -m 644 "$app_icon" "$fwork/metadata/us.dasmat.losos.companion/en-US/icon.png"

(
  cd "$fwork"
  if [ "$signed" = true ]; then
    fdroid update --create-metadata
  else
    fdroid update --create-metadata --nosign
  fi
)

fingerprint=""
if [ "$signed" = true ]; then
  FDROID_STORE_PASS="$kspass" keytool -exportcert -alias "$alias" \
    -keystore "$keystore" -storepass:env FDROID_STORE_PASS 2>/dev/null \
    | sha256sum | cut -d' ' -f1 | tr '[:lower:]' '[:upper:]' > "$WORK/fingerprint"
  fingerprint=$(cat "$WORK/fingerprint")
  if [ "${#fingerprint}" -ne 64 ]; then
    echo "::error::could not read the F-Droid signing certificate fingerprint" >&2
    exit 1
  fi
fi

if [ "$publishable" = true ]; then
  rm -rf "$OUT/fdroid"
  mkdir -p "$OUT/fdroid"
  cp -a "$fwork/repo" "$OUT/fdroid/repo"
  rm -rf "$OUT/fdroid/repo/status"
  if [ "$signed" = true ]; then
    printf '%s\n' "$fingerprint" > "$OUT/fdroid/repo/fingerprint.txt"
    echo "::notice::F-Droid repo is signed at ${BASE_URL}/fdroid/repo; add it with fingerprint ${fingerprint} (${BASE_URL}/fdroid/repo?fingerprint=${fingerprint})."
  fi
  jq -n --argjson signed "$signed" --argjson releases "$count" --arg fingerprint "$fingerprint" \
    '{produced: true, signed: $signed, releases: $releases} + (if $fingerprint == "" then {} else {fingerprint: $fingerprint} end)' \
    > "$OUT/status.json"
else
  rm -rf "$OUT/fdroid"
  jq -n --argjson releases "$count" \
    --arg reason "FDROID_KEYSTORE_BASE64 is not set in the fdroid environment" \
    '{produced: false, signed: false, releases: $releases, reason: $reason}' > "$OUT/status.json"
  notice="F-Droid repo was built and checked but not published because FDROID_KEYSTORE_BASE64 is not set in the fdroid environment."
  echo "::notice::$notice"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    printf '### F-Droid repository not published\n\n%s\n' "$notice" >> "$GITHUB_STEP_SUMMARY"
  fi
fi
