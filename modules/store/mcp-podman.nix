# What a store MCP server's quadlet is made with (modules/quadlets.nix): the
# generator of its .container file, and the [Service] lines that run it on
# rootless Podman as the owner's account.
{ pkgs, config }:
let
  uid = toString config.users.users.notshared.uid;
  storage = pkgs.writeText "losos-store-notshared-storage.conf" ''
    [storage]
    driver = "overlay"
    graphroot = "/var/lib/losos-podman/notshared/storage"
    runroot = "/run/user/${uid}/containers"
  '';
in
{
  generator = import ./quadlet-text.nix { inherit pkgs; };
  service = pkgs.writeText "losos-store-mcp-service.conf" ''
    [Service]
    User=notshared
    Group=notshared
    Environment="XDG_RUNTIME_DIR=/run/user/${uid}"
    Environment="CONTAINERS_STORAGE_CONF=${storage}"
    Environment="PATH=/run/wrappers/bin:${config.virtualisation.podman.package}/bin"
    Restart=on-failure
    RestartSec=5s
  '';
}
