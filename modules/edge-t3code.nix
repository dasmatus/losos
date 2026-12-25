# T3 Code on the edge (losos.edgeGateway.t3code): one T3 Code for a person's
# boxes, signed in once, whose agents run in the T3 Code machine of the least
# busy box (losos.t3code.enable on each). Imported by modules/edge.nix.
#
# T3 starts an agent through a shim, which connects to the registrar's door
# (edge/registrar/src/t3code/), a unix socket in a folder only root and the
# group losos-t3code enter. The registrar picks the box, proves itself to the
# worker there and then only passes bytes on. It holds the boxes' tokens; T3
# never sees one. T3 itself, its sandbox and its sign-in are in
# modules/edge-t3code/: server.nix says how it is held and why.
#
# Whoever is signed in to this T3 Code can run programs in every listed
# box's machine, so the operator names the boxes. That a box is paired or
# enrolled here is not enough.
{ config, lib, ... }:
let
  cfg = config.losos.edgeGateway;
  t3 = cfg.t3code;

  # Made by root, setgid, so the socket is the group's to open and only
  # root can put a file there.
  folder = "/run/losos-t3code";
in
{
  imports = [
    ./edge-t3code/options.nix
    ./edge-t3code/net.nix
    ./edge-t3code/status.nix
    ./edge-t3code/server.nix
  ];

  options.losos.edgeGateway.t3code = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Run T3 Code on this edge for the boxes in
        losos.edgeGateway.t3code.boxes. It is signed in once, and each new
        agent starts on the least busy of those boxes.
      '';
    };
    boxes = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [
        "den"
        "attic"
      ];
      description = ''
        The boxes that run the agents, by their ids in
        losos.edgeGateway.tenants. All of them must belong to the person who
        signs in: that person can run programs in each one's T3 Code machine,
        and each box can read the sign-in code. Each box turns on
        losos.t3code.enable itself. A box behind another edge cannot be one.
      '';
    };
  };

  config = lib.mkIf (cfg.enable && t3.enable) {
    assertions = [
      {
        assertion = t3.boxes != [ ];
        message = "losos.edgeGateway.t3code.enable needs at least one box in losos.edgeGateway.t3code.boxes.";
      }
      {
        assertion = lib.allUnique t3.boxes;
        message = "losos.edgeGateway.t3code.boxes lists a box twice.";
      }
      {
        assertion = cfg.lan.openEnrolment || lib.all (id: cfg.tenants ? ${id}) t3.boxes;
        message = "losos.edgeGateway.t3code.boxes may only list ids in losos.edgeGateway.tenants.";
      }
    ];

    users.users.losos-t3code = {
      isSystemUser = true;
      group = "losos-t3code";
      description = "T3 Code on the edge";
      # What its unit calls /var/lib/losos-t3code.
      home = "/home/coder";
    };
    users.groups.losos-t3code = { };
    systemd.tmpfiles.rules = [ "d ${folder} 2750 root losos-t3code - -" ];

    lososInternal.registrarArgs = [
      "--t3code-socket"
      "${folder}/door.sock"
      "--t3code-boxes"
      (lib.concatStringsSep "," t3.boxes)
      # Written by root (edge-t3code/status.nix) as
      # {"state":"waiting","code":"ABCD-EFGH"}; the states are starting,
      # waiting, connected and failed (t3code/status.rs).
      "--t3code-status-file"
      "${folder}/status.json"
    ];
  };
}
