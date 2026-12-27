# losos-disk-key: the ways into the encrypted disk. modules/network-unlock.nix
# and modules/unlock-server.nix run it from their units, and lososd runs it for
# Settings, Security (backend/src/unlock_server.rs).
#
#   status           {"chip": the TPM2 alone opens the disk, "booted": this
#                    boot opened it through the Tang server}
#   recovery         make the recovery code a passphrase of the disk
#   seal URL THUMB   seal the key to the TPM2 and a Tang server, for the next
#                    rebuild to put into the initrd
#   forget-chip      take away the TPM2's own key slot
#   chip             give it back, and take the recovery code away
#
# Exit 3: the Tang server did not answer with that key. Exit 4: the box has no
# recovery code yet.
device=/dev/persist-vg/persist
keyfile=/etc/keys/persist-keyfile
jwe=/etc/keys/persist.jwe
code_file=/var/secrets/losos-recovery-code
slot_file=/var/lib/losos-unlock/slot
umask 077

# Whether the key on stdin opens the disk. Without --disable-external-tokens
# the TPM2's token opens it first and any key looks right.
opens() {
  cryptsetup open --test-passphrase --disable-external-tokens --key-file=- "$@" "$device" 2>/dev/null
}

has_chip() {
  cryptsetup luksDump --dump-json-metadata "$device" \
    | jq -e 'any(.tokens[]; .type == "systemd-tpm2")' >/dev/null
}

recovery() {
  local code old slot
  code=$(tr -d '\n' 2>/dev/null <"$code_file") || return 4
  [ -n "$code" ] || return 4
  if printf '%s' "$code" | opens; then
    return 0
  fi
  old=$(cat "$slot_file" 2>/dev/null || true)
  # luksAddKey does not say which slot it took, so look for it afterwards. The
  # slot is remembered, so a new code replaces the old one.
  printf '%s' "$code" | cryptsetup luksAddKey --key-file="$keyfile" --new-keyfile=- "$device"
  for slot in $(seq 0 31); do
    if printf '%s' "$code" | opens --key-slot "$slot"; then
      if [ -n "$old" ] && [ "$old" != "$slot" ]; then
        cryptsetup luksKillSlot --key-file="$keyfile" "$device" "$old" || true
      fi
      mkdir -p "$(dirname "$slot_file")"
      printf '%s\n' "$slot" >"$slot_file"
      echo "recovery code added as the console passphrase (slot $slot)" >&2
      return 0
    fi
  done
  echo "added the recovery code but could not find its slot" >&2
  return 1
}

seal() {
  local policy new
  if ! curl -fsS --connect-timeout 5 --max-time 15 -o /dev/null "$1/adv/$2"; then
    return 3
  fi
  recovery || return $?
  policy=$(jq -nc --arg url "$1" --arg thp "$2" \
    '{t: 2, pins: {tpm2: {}, sss: {t: 1, pins: {tang: [{url: $url, thp: $thp}]}}}}')
  new=$(mktemp "$jwe.XXXXXX")
  # Nothing is put in place that does not give the very key back.
  if timeout 60 clevis encrypt sss "$policy" -y <"$keyfile" >"$new" \
    && timeout 60 clevis decrypt <"$new" | cmp -s - "$keyfile"; then
    sync "$new"
    mv -f "$new" "$jwe"
    # This boot has shown nothing about the server just chosen.
    rm -f /run/losos-tang-opened
    sync
    return 0
  fi
  rm -f "$new"
  echo "the disk key could not be sealed to the TPM2 and $1" >&2
  return 1
}

forget_chip() {
  has_chip || return 0
  # Two ways in are proved before the third goes.
  recovery || return $?
  if ! timeout 60 clevis decrypt <"$jwe" | opens; then
    echo "the Tang server does not open the disk, so the chip's key stays" >&2
    return 1
  fi
  systemd-cryptenroll --wipe-slot=tpm2 "$device"
}

chip() {
  if ! has_chip; then
    systemd-cryptenroll --tpm2-device=auto --tpm2-pcrs= --unlock-key-file="$keyfile" "$device"
  fi
  if [ -s "$slot_file" ]; then
    cryptsetup luksKillSlot --key-file="$keyfile" "$device" "$(cat "$slot_file")" || true
    rm -f "$slot_file"
  fi
}

status() {
  local chip=false booted=false
  if has_chip; then chip=true; fi
  if [ -e /run/losos-tang-opened ]; then booted=true; fi
  printf '{"chip":%s,"booted":%s}\n' "$chip" "$booted"
}

case "${1:-}" in
  status) status ;;
  recovery) recovery ;;
  seal) seal "$2" "$3" ;;
  forget-chip) forget_chip ;;
  chip) chip ;;
  *)
    echo "usage: losos-disk-key status|recovery|seal URL THUMBPRINT|forget-chip|chip" >&2
    exit 2
    ;;
esac
