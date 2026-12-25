# ../invariants.nix for the T3 Code machines (modules/t3code.nix): true, or a
# throw that says what is lost. A mesh box with the switch on, once with
# sharing on and once without.
{ lib, self, must }:

let
  box =
    sharing:
    (self.nixosConfigurations.install.extendModules {
      modules = [
        {
          losos.hostName = lib.mkForce "invariants";
          losos.edgeGateway.tunnel.enable = lib.mkForce true;
          losos.cluster.enable = lib.mkForce true;
          losos.sharingMyStorage = lib.mkForce sharing;
          losos.t3code.enable = lib.mkForce true;
          losos.t3code.machines = lib.mkForce 2;
        }
      ];
    }).config;
  shares = box true;
  alone = box false;

  units = c: lib.filter (lib.hasPrefix "losos-t3code-") (builtins.attrNames c.systemd.services);
  told = c: c.systemd.services.lososd.environment;
  daemon = "losos-docker-mesh.service";
  first = shares.systemd.services.losos-t3code-1;
  start = first.serviceConfig.ExecStart;
in
assert must (units shares == [ "losos-t3code-1" "losos-t3code-2" ])
  "two T3 Code machines on a sharing mesh box are the units ${toString (units shares)}";
assert must (lib.elem "multi-user.target" first.wantedBy) "an Apply does not start a new T3 Code machine";
assert must (lib.elem daemon first.wantedBy && lib.elem daemon first.bindsTo && lib.elem daemon first.after)
  "a T3 Code machine does not come and go with docker-mesh: after a restart of the daemon it stays down";
assert must (first.serviceConfig.StandardOutput == "null")
  "a T3 Code machine's console, with its sign-in code, goes to the journal";
assert must (!(lib.hasInfix ''\"port\"'' start) && !(lib.hasInfix "--publish" start))
  "a T3 Code machine has a port, and nothing may reach into it";
assert must ((told shares).LOSOS_T3CODE_MACHINES == "2" && (told shares).LOSOS_T3CODE_BLOCKED == "")
  "lososd does not know of the T3 Code machines, so the Machines page cannot show them";
assert must (units alone == [ ] && (told alone).LOSOS_T3CODE_BLOCKED == "sharing")
  "a box with sharing off runs T3 Code machines, or does not say that sharing is what is missing";
true
