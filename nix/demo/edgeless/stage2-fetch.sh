#!/usr/bin/env bash
# The programs that download: aria2c, fetched first where it is missing, then curl or wget.

# fetch URL FILE [HEADER...]: one small file with curl or wget; - is standard output.
fetch() {
  local url="$1" file="$2" words=() line
  shift 2
  for line in "$@"; do words+=(--header "$line"); done
  if have curl; then curl "${words[@]}" -fsSL --retry 3 -o "$file" "$url"
  elif have wget; then wget "${words[@]}" -q --tries=3 -O "$file" "$url"
  else die "need curl or wget"; fi
}

# An anonymous pass for one package of GitHub's registry, which wants one for public files too.
registry_pass() {
  fetch "https://ghcr.io/token?scope=repository:$1:pull" - | python3 -c 'import json,sys; print(json.load(sys.stdin)["token"])' 2>/dev/null
}

# The standalone aria2c that CI builds and keeps in the registry, checked by its checksum.
fetch_aria2() {
  local images="https://ghcr.io/v2/dasmatus/losos/images" file="$DIR/bin/aria2c" pass sum
  [ -x "$file" ] && return 0
  log "aria2c is missing, downloading it"
  mkdir -p "$DIR/bin"
  pass="$(registry_pass dasmatus/losos/images)" || return 1
  sum="$(fetch "$images/manifests/main-x86_64" - "Authorization: Bearer $pass" "Accept: application/vnd.oci.image.manifest.v1+json" |
    python3 -c 'import json,sys
print(next(l["digest"] for l in json.load(sys.stdin)["layers"] if l["annotations"]["org.opencontainers.image.title"] == "aria2c"))' 2>/dev/null)" || return 1
  fetch "$images/blobs/$sum" "$file.new" "Authorization: Bearer $pass" || return 1
  [ "sha256:$(sha256_file "$file.new")" = "$sum" ] || { rm -f "$file.new"; return 1; }
  chmod 755 "$file.new" && mv "$file.new" "$file"
}

find_aria2() {
  [ -z "${ARIA2+x}" ] || return 0
  ARIA2=""
  if have aria2c; then ARIA2=aria2c
  elif fetch_aria2; then ARIA2="$DIR/bin/aria2c"
  else log "no aria2c to download, carrying on with curl or wget"; fi
}

# The standalone aria2c knows one place for certificates; distributions use several.
aria2_certificates() {
  local file
  [ "$ARIA2" != aria2c ] || return 0
  for file in "${SSL_CERT_FILE:-}" /etc/ssl/certs/ca-certificates.crt /etc/pki/tls/certs/ca-bundle.crt /etc/ssl/ca-bundle.pem /etc/ssl/cert.pem; do
    if [ -n "$file" ] && [ -r "$file" ]; then printf '%s\n' "--ca-certificate=$file"; return 0; fi
  done
}

# download_once URL FILE [HEADER...]: one try, carrying on from what is there.
# Sixteen connections is the most aria2 opens to one server.
download_once() {
  local url="$1" file="$2" words=() line
  shift 2
  for line in "$@"; do words+=(--header "$line"); done
  if [ -n "$ARIA2" ]; then
    line="$(aria2_certificates)"
    [ -z "$line" ] || words+=("$line")
    "$ARIA2" "${words[@]}" -x 16 -s 16 -k 1M --continue=true --auto-file-renaming=false --allow-overwrite=true --console-log-level=warn --summary-interval=5 -d "$(dirname "$file")" -o "$(basename "$file")" "$url"
  elif have curl; then curl "${words[@]}" -fSL -C - -o "$file" "$url"
  elif have wget; then wget "${words[@]}" -c -O "$file" "$url"
  else die "need aria2c, curl or wget to download $(basename "$file")"; fi
}
