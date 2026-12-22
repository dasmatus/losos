# An edge named by the machine a box runs on, for boxes in VMs.
#
# A host starts QEMU with the credential `losos.edge-url`
#
#   -smbios type=11,value=io.systemd.credential:losos.edge-url=https://…
#
# and lososd looks for that edge besides the LAN, exactly as if
# losos.edgeGateway.registrarUrl named it: a gateway on the LAN still comes
# first, and it is found but not dialled for a tunnel. It lets the demo
# scripts (nix/demo/*/bootstrap.ts) name an edge for the published images
# without building one. With no such credential, which is every box on real
# hardware, the unit's condition skips it and nothing changes.
#
# It trusts nobody new. Whoever sets a machine's SMBIOS strings can already
# hand systemd credentials that set root's password. The box's own setting
# wins, and an edgeless box ignores it.
{
  config,
  lib,
  ...
}:

let
  credential = "losos.edge-url";
  envFile = "/run/losos-edge-from-host/env";
in
{
  config =
    lib.mkIf
      (
        config.losos.backend.package != null
        && !config.losos.edgeless
        && config.losos.edgeGateway.registrarUrl == null
      )
      {
        systemd.services.losos-edge-from-host = {
          description = "The edge this box's host names";
          before = [ "lososd.service" ];
          wantedBy = [ "lososd.service" ];
          unitConfig.ConditionCredential = credential;
          serviceConfig = {
            Type = "oneshot";
            RemainAfterExit = true;
            RuntimeDirectory = "losos-edge-from-host";
            ImportCredential = credential;
          };
          # One http(s) address of plain characters, or nothing: the line
          # goes into lososd's environment.
          script = ''
            url=$(cat "$CREDENTIALS_DIRECTORY/${credential}")
            if [[ ! $url =~ ^https?://[A-Za-z0-9._:/-]+$ ]]; then
              echo "the host's ${credential} is not an http(s) address" >&2
              exit 1
            fi
            printf 'LOSOS_EDGE_URL=%s\n' "$url" > ${envFile}
          '';
        };
        systemd.services.lososd.serviceConfig.EnvironmentFile = [ "-${envFile}" ];
      };
}
