# A Nix store that a power cut does not empty.
#
# Nix records a store path as valid as soon as it is written, while the
# contents of its files wait in memory for up to 30 s. A box that loses power
# in between keeps the record and comes back with empty files, and every
# rebuild that reads one stops with "syntax error, unexpected end of file":
# the path is valid, so Nix never fetches it again. This has Nix put the
# contents on the disk before the record. nix/tests/store-power-cut.nix cuts
# the power to prove it.
{
  nix.settings.fsync-store-paths = true;
}
