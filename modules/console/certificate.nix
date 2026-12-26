# The certificate's fingerprints on the console panel (modules/console.nix).
#
# The setup page hands the certificate out over plain http, so nothing on
# that page can vouch for the file: whoever could swap the file could swap
# the page. This screen can, because nothing on the network reaches it.
{ config, lib }:

rec {
  # SHA-256, then the SHA-1 Windows calls the thumbprint, one a line. The
  # losos-setup-state unit writes it (modules/setup.nix).
  file = "/var/lib/losos-setup/fingerprints";

  # Adds to the caller's `body`; nothing before the file is there.
  rows = lib.optionalString config.losos.tls.enable ''
    local -a print=()
    if [ -r ${file} ]; then mapfile -t print < ${file}; fi
    if (( ''${#print[@]} == 2 )); then
      body+=(
        "~The certificate file must show this SHA-256 fingerprint:"
        " ''${print[0]:0:47}"
        " ''${print[0]:48}"
        "~or, in Windows, this thumbprint:"
        " ''${print[1]}"
        ""
      )
    fi
  '';
}
