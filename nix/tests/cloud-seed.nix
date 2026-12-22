# cloud-seed (nix/tests/cloud-seed.py) beside the drawings it imports
# (nix/tests/team_photos.py), for the tests that fill a LosOS Cloud account.
{ pkgs, python }:

let
  dir = pkgs.runCommand "cloud-seed" { } ''
    mkdir $out
    cp ${./cloud-seed.py} $out/cloud_seed.py
    cp ${./team_photos.py} $out/team_photos.py
  '';
in
pkgs.writeShellScriptBin "cloud-seed" ''
  exec ${python}/bin/python3 ${dir}/cloud_seed.py "$@"
''
