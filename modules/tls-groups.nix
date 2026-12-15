# The key exchanges every TLS listener of the box's nginx offers.
#
# X25519MLKEM768 first: the hybrid of X25519 and ML-KEM-768 (FIPS 203) that
# Chrome, Firefox, Safari, curl on OpenSSL 3.5 and rustls on aws-lc-rs all
# send. A recording of today's traffic then stays closed even to someone who
# later has a quantum computer, as long as either half holds. X25519 and the
# two NIST curves stay behind it for clients that have not moved yet.
#
# OpenSSL 3.5 and newer already put the hybrid first by default. It is
# written down here so that a different TLS library under nginx, or a
# hardening profile copied in later, cannot drop it without
# nix/tests/tls.nix going red. One directive in each context covers every
# server in it: the front vhost on 443, its QUIC listener, the chat
# federation listener, and the stream listeners of public-tls.nix and
# hidden-services.nix.
{ lib, config, ... }:

let
  groups = "X25519MLKEM768:X25519:prime256v1:secp384r1";
in
{
  config = lib.mkIf config.services.nginx.enable {
    services.nginx.appendHttpConfig = ''
      ssl_ecdh_curve ${groups};
    '';
    services.nginx.streamConfig = ''
      ssl_ecdh_curve ${groups};
    '';
  };
}
