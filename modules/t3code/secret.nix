# The worker's cloud-init document with its secret (worker.nix), written on
# the box right before the machine starts. The document in the store has no
# secret. The secret is made from the token the box shows its edge, so the
# edge can make it too, and the machine never learns the token.
#
# It passes through pipes and shell variables only, never an argument. The
# file is in memory, for the mesh daemon alone: as the root of its own
# containers that user is who reads it.
{
  pkgs,
  registrar,
  tokenFile,
  document,
  file,
}:
let
  asDaemon = "${pkgs.util-linux}/bin/setpriv --reuid=docker-mesh --regid=docker-mesh --clear-groups";
  keep = pkgs.writeShellScript "losos-t3code-keep" ''
    set -eu
    umask 077
    ${pkgs.coreutils}/bin/cat >${file}.new
    ${pkgs.coreutils}/bin/mv ${file}.new ${file}
  '';
in
pkgs.writeShellScript "losos-t3code-secret" ''
  set -euo pipefail
  secret=$(${registrar}/bin/losos-registrar t3code-secret --token-file ${pkgs.lib.escapeShellArg tokenFile})
  {
    echo '#cloud-config'
    echo "#losos-t3-secret: $secret"
    ${pkgs.coreutils}/bin/tail -n +2 ${document}
  } | ${asDaemon} ${keep}
''
