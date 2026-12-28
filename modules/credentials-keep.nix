# Puts a sealed secret in place so that a power cut cannot lose it:
#
#   ${keepSecret} NEW PLACE
#
# NEW is a finished file beside PLACE. Its bytes reach the disk before the
# rename and the rename before this returns. Without the first sync ext4 can
# write the rename out seconds ahead of the bytes, and the box then comes
# back with an empty file where the secret was. Without the second, a secret
# just reported as saved can still be missing.
#
# losos-project/common's losos-credentials does the same for what lososd seals.
{ pkgs }:
pkgs.writeShellScript "losos-keep-secret" ''
  set -euo pipefail
  PATH=${pkgs.coreutils}/bin
  chmod 0600 "$1"
  sync "$1"
  mv -f "$1" "$2"
  sync "$(dirname "$2")"
''
