# The key exchanges every TLS listener of the box's nginx offers, by
# losos-project/common's tls-groups module (losos.common.tlsGroups): the
# hybrid X25519MLKEM768 first, so a recording of today's traffic stays closed
# even to someone who later has a quantum computer, then X25519 and the two
# NIST curves for clients that have not moved yet.
#
# One directive in each context covers every server in it: the front vhost on
# 443, its QUIC listener, the chat federation listener, and the stream
# listeners of public-tls.nix and hidden-services.nix. nix/tests/tls.nix goes
# red if the hybrid is dropped.
{
  imports = [ "${import ../nix/common.nix}/modules/tls-groups" ];

  losos.common.tlsGroups.enable = true;
}
