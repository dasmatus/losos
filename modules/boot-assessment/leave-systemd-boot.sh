# Remove what systemd-boot left on the ESP of a box that now boots GRUB.
#
#   losos-leave-systemd-boot --keep-running   all but the running generation
#   losos-leave-systemd-boot --if-grub        everything, once GRUB started
#                                             this boot
#
# ESP is the ESP's mount point, BOOTED the running system (by default
# /run/booted-system). systemd-boot keeps its entries in loader/entries and
# the kernels and initrds they name in EFI/nixos; its own binaries are
# EFI/systemd and, unless GRUB has replaced it, the removable path
# EFI/BOOT/BOOTX64.EFI, which modules/boot.nix refreshes.

esp=${ESP:?}
[ -d "$esp/loader" ] || exit 0

case ${1:?} in
  --keep-running)
    running=$(readlink -e "${BOOTED:-/run/booted-system}" || true)
    keep=
    for entry in "$esp"/loader/entries/*.conf; do
      [ -e "$entry" ] || continue
      if [ -n "$running" ] && grep -q "init=$running/init" "$entry"; then
        keep=$entry
      else
        rm -f "$entry"
      fi
    done
    for file in "$esp"/EFI/nixos/*; do
      [ -e "$file" ] || continue
      name=${file#"$esp"}
      if [ -z "$keep" ] || ! grep -qF "$name" "$keep"; then
        rm -f "$file"
      fi
    done
    echo "systemd-boot keeps only ${keep:-no entry}; GRUB takes over."
    ;;
  --if-grub)
    grep -q 'BOOT_IMAGE=' /proc/cmdline || exit 0
    rm -rf "$esp/loader" "$esp/EFI/nixos" "$esp/EFI/systemd"
    echo "GRUB started this box; systemd-boot's files are gone."
    ;;
esac
