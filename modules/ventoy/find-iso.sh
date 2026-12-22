# Put a loop device on the ISO Ventoy started (modules/ventoy.nix).
#
# `$variable` is Ventoy's EFI variable, little-endian. After the 4 bytes of
# attributes every EFI variable starts with:
#     4  "  www.ventoy.net"
#    21  the disk's GUID, which is also at byte 384 of that disk
#    45  the partition's number, then a number for its filesystem
#    49  the path of the ISO in it, UTF-8, padded with NULs to 384 bytes
#   485  the disk's MBR signature, also at byte 440 of that disk

stick=/run/losos-ventoy

# To the journal and the screen, like losos-verify-medium.
say() {
  echo "LosOS: $1"
  echo "LosOS: $1" > /dev/console 2>/dev/null || true
}

give_up() {
  # The boot screen would cover the reason.
  if [ -x /bin/plymouth ]; then /bin/plymouth quit || true; fi
  say "$1"
  exit 1
}

# hex FILE OFFSET LENGTH
hex() {
  od -An -v -t x1 -j "$2" -N "$3" "$1" 2>/dev/null | tr -d ' \n'
}

number() {
  od -An -t u2 -j "$1" -N 2 "$variable" | tr -d ' '
}

# The disk with this GUID and signature, and on it the partition.
find_partition() {
  local wanted index name disk entry
  wanted=$(hex "$variable" 21 16)$(hex "$variable" 485 4)
  index=$(number 45)
  for name in /sys/block/*; do
    disk=/dev/${name##*/}
    case "$disk" in
      /dev/loop* | /dev/ram* | /dev/dm-* | /dev/sr*) continue ;;
    esac
    [ "$(hex "$disk" 384 16)$(hex "$disk" 440 4)" = "$wanted" ] || continue
    for entry in "$name"/*/partition; do
      [ "$(cat "$entry" 2>/dev/null)" = "$index" ] || continue
      entry=${entry%/partition}
      echo "/dev/${entry##*/}"
      return 0
    done
  done
  return 1
}

# USB sticks can take a while to show up.
wait_for_partition() {
  for _ in {1..120}; do
    find_partition && return 0
    sleep 0.5
  done
  return 1
}

filesystem() {
  case "$(number 47)" in
    0) echo exfat ;;
    1) echo ntfs3 ;;
    2) echo ext4 ;;
    3) echo xfs ;;
    4) echo udf ;;
    5) echo vfat ;;
    *) echo auto ;;
  esac
}

# "  www.ventoy.net"
[ "$(hex "$variable" 4 16)" = 20207777772e76656e746f792e6e6574 ] ||
  give_up "Ventoy did not say where the ISO is. Write the ISO straight to a stick instead."
partition=$(wait_for_partition) ||
  give_up "the Ventoy stick did not show up. Try another USB port."
IFS= read -r -d "" iso < <(tail -c +50 "$variable")

type=$(filesystem)
modprobe "$type" 2>/dev/null || true
mkdir -p "$stick"
mount -t "$type" -o ro "$partition" "$stick" ||
  give_up "the Ventoy stick's $type partition $partition could not be opened."
losetup --find --read-only "$stick$iso" ||
  give_up "$iso on the Ventoy stick could not be opened. Copy it to the stick again."
say "found the installer on the Ventoy stick: $partition, $iso"
