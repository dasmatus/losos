#!/usr/bin/env bash

asset_path() {
  local role="$1" name
  name="$(asset_field "$role" name)"
  [ -n "$name" ] || die "release $TAG has no $role asset"
  printf '%s/%s\n' "$IMAGES_DIR" "$name"
}

sidecar_sha() {
  local name="$1" dest="$2" url
  url="$(asset_sha_url_by_name "$name")"
  if [ -n "$url" ]; then
    local text
    text="$(curl -fsSL -H 'User-Agent: losos-demo' "$url" 2>/dev/null || true)"
    if [ -n "$text" ]; then
      printf '%s\n' "$text" > "$dest.sha256"
      printf '%s\n' "$text" | grep -Eo '[0-9a-fA-F]{64}' | head -n1 | tr 'A-F' 'a-f'
      return 0
    fi
  fi
  if [ -f "$dest.sha256" ]; then
    grep -Eo '[0-9a-fA-F]{64}' "$dest.sha256" | head -n1 | tr 'A-F' 'a-f'
  fi
}

direct_url() {
  local url="$1" sha="$2"
  case "$url" in
    https://ghcr.io/v2/*) ;;
    *) printf '%s\n' "$url"; return 0 ;;
  esac
  local repo token location
  repo="${url#https://ghcr.io/v2/}"
  token="$(curl -fsS "https://ghcr.io/token?scope=repository:${repo}:pull" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("token",""))')"
  location="$(curl -sSI -H "Authorization: Bearer $token" "https://ghcr.io/v2/${repo}/blobs/sha256:${sha}" | awk 'tolower($1)=="location:" {gsub("\r","",$2); print $2}' | tail -n1)"
  [ -n "$location" ] || die "the registry answered without a location for $url"
  printf '%s\n' "$location"
}

download_file() {
  local url="$1" dest="$2" name="$3" sha="$4"
  local picked=""
  if have aria2c; then picked=aria2c; elif have curl; then picked=curl; else die "need aria2c or curl to download $name"; fi
  local i
  for i in 1 2 3 4 5; do
    local real
    real="$(direct_url "$url" "$sha")"
    if [ "$picked" = "aria2c" ]; then
      aria2c -x 16 -s 16 -k 1M --continue=true --auto-file-renaming=false --allow-overwrite=true --summary-interval=5 -d "$(dirname "$dest")" -o "$name" "$real" && return 0
    else
      curl -fSL -C - -o "$dest" "$real" && return 0
    fi
    log "download attempt $i failed for $name, retrying"
  done
  die "could not download $name"
}

ensure_asset() {
  local name="$1" role url sha_url size dest expected got
  role="$(asset_role_by_name "$name")"
  url="$(asset_url_by_name "$name")"
  size="$(asset_size_by_name "$name")"
  mkdir -p "$IMAGES_DIR"
  dest="$IMAGES_DIR/$name"
  local prepared="$dest.sha256.resized" mark="$dest.min-size"

  if [ "$role" = "demo-disk" ] && [ -f "$dest" ] && [ -f "$prepared" ] && [ -f "$mark" ]; then
    expected="$(grep -Eo '[0-9a-fA-F]{64}' "$prepared" | head -n1 | tr 'A-F' 'a-f' || true)"
    if [ -n "$expected" ] && [ "$(sha256_file "$dest")" = "$expected" ]; then
      log "cached $name (resized)"
      return 0
    fi
  fi

  expected="$(sidecar_sha "$name" "$dest" || true)"
  if [ -f "$dest" ]; then
    if [ -n "$expected" ]; then
      got="$(sha256_file "$dest")"
      if [ "$got" != "$expected" ]; then
        log "$name failed its cached checksum; downloading again"
        rm -f "$dest" "$prepared" "$mark"
      else
        log "cached $name"
        return 0
      fi
    elif [ "${size:-0}" -gt 0 ] && [ "$(stat -c%s "$dest")" = "$size" ]; then
      log "cached $name"
      return 0
    else
      log "$name has the wrong size; downloading again"
      rm -f "$dest" "$prepared" "$mark"
    fi
  else
    rm -f "$prepared" "$mark"
  fi

  log "downloading $name$([ "${size:-0}" -gt 0 ] && printf ' (%s MiB)' "$((size/1048576))" || true)"
  download_file "$url" "$dest" "$name" "$expected"
  if [ -n "$expected" ]; then
    got="$(sha256_file "$dest")"
    [ "$got" = "$expected" ] || { rm -f "$dest"; die "SHA-256 mismatch for $name: expected $expected, got $got"; }
  elif [ "${size:-0}" -gt 0 ]; then
    got="$(stat -c%s "$dest")"
    [ "$got" = "$size" ] || die "size mismatch for $name: expected $size, got $got"
  fi
  log "ready $name"
}

prepare_box_image() {
  local name="$1" role dest mark want min virtual
  role="$(asset_role_by_name "$name")"
  [ "$role" = "demo-disk" ] || return 0
  dest="$IMAGES_DIR/$name"
  mark="$dest.min-size"
  want="50G"
  min=$((50 * 1024 * 1024 * 1024))
  virtual="$("$QEMU_IMG" info --output=json "$dest" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("virtual-size",0))')"
  if [ "${virtual:-0}" -lt "$min" ]; then
    log "resizing $name to $want minimum (was $(( ${virtual:-0} / 1073741824 )) GiB virtual)"
    "$QEMU_IMG" resize "$dest" "$want"
  fi
  local hash
  hash="$(sha256_file "$dest")"
  printf '%s\n' "$want" > "$mark"
  printf '%s  %s\n' "$hash" "$name" > "$dest.sha256.resized"
  log "box image ready: $name (>= $want, sha256 $hash)"
}

download_assets() {
  local name
  while IFS= read -r name; do [ -n "$name" ] || continue; ensure_asset "$name"; done < <(asset_names)
  while IFS= read -r name; do [ -n "$name" ] || continue; prepare_box_image "$name"; done < <(asset_names)
}
