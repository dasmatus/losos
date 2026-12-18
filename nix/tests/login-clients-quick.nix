# For nix/tests/agents.nix: LosOS Login's clients file (modules/login-clients.nix)
# with the companion's access token living 90 seconds instead of an hour,
# so the test sees it refreshed. The file is a store path, so this is a
# BindReadOnlyPaths= entry that puts the copy in its place for the unit.
{ pkgs }:
let
  clients = import ../../modules/login-clients.nix {
    inherit pkgs;
    digestFile = "/run/credentials/losos-login.service/oidc-lososd-digest";
  };
  quick = pkgs.runCommand "losos-login-clients-quick.json" { } ''
    ${pkgs.jq}/bin/jq '(.clients[] | select(.id == "losos-companion") | .access_seconds) = 90' \
      ${clients} > $out
  '';
in
[ "${quick}:${clients}" ]
