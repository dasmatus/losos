# ../invariants.nix for the T3 Code machine (modules/t3code.nix): true, or a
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
        }
      ];
    }).config;
  shares = box true;
  alone = box false;

  units = c: lib.filter (lib.hasPrefix "losos-t3code-") (builtins.attrNames c.systemd.services);
  told = c: c.systemd.services.lososd.environment;
  daemon = "losos-docker-mesh.service";
  unit = shares.systemd.services.losos-t3code-machine;
  run = unit.serviceConfig;
  opened = shares.networking.firewall;
  worker = import ../../../modules/t3code/worker.nix;
  guest = import ../../../modules/t3code/guest.nix { inherit (self.nixosConfigurations.install) pkgs; };
  has = word: lib.hasInfix word worker.unit;
in
assert must (units shares == [ "losos-t3code-machine" ])
  "T3 Code on a sharing mesh box is the units ${toString (units shares)}";
assert must (lib.elem "multi-user.target" unit.wantedBy) "an Apply does not start the T3 Code machine";
assert must (lib.elem daemon unit.wantedBy && lib.elem daemon unit.bindsTo && lib.elem daemon unit.after)
  "the T3 Code machine does not come and go with docker-mesh: after a restart of the daemon it stays down";
assert must (run.StandardOutput == "null")
  "the T3 Code machine's console, which an agent can write to, goes to the journal";
assert must (shares.lososInternal.tunnelServices.t3code or null == 22350)
  "the tunnel does not carry the T3 Code worker, so its edge cannot start an agent on this box";
assert must (lib.hasInfix ''\"port\":22350'' run.ExecStart)
  "the T3 Code machine has no port, so the tunnel leads nowhere";
assert must (
  !(lib.elem 22350 opened.allowedTCPPorts)
  && !(lib.any (range: range.from <= 22350 && 22350 <= range.to) opened.allowedTCPPortRanges)
) "the firewall opens the T3 Code worker's port to the LAN: only the tunnel leads there";
assert must (lib.any (lib.hasInfix "losos-t3code-secret") run.ExecStartPre)
  "the T3 Code worker starts without its secret, so no edge can prove itself to it";
assert must (lib.hasInfix "NOPASSWD" guest.text && !(has "NoNewPrivileges"))
  "an agent in the T3 Code machine has no sudo, which t3os promises it";
assert must (
  has "ConditionPathExists=/var/lib/t3os/done"
  && lib.hasInfix "losos-t3os.service" guest.text
  && lib.hasInfix "cloud-images.ubuntu.com" shares.lososInternal.t3code.image
) "the T3 Code machine is no t3os, or takes agents before it is one";
assert must (
  !(lib.hasInfix "npm install" guest.text) && lib.hasInfix "/opt/losos/bin/bun add" guest.text
) "the T3 Code machine downloads Claude Code with npm in place of LosOS's Bun";
assert must (
  !(has "User=coder")
  && !(has "AmbientCapabilities")
  && has "LOSOS_T3_USER=1000:1000"
  && has "LOSOS_T3_SECRET_FILE=/run/losos-t3code/secret"
  && has "LOSOS_T3_HOME=/home/coder\n"
) "the T3 Code worker shares its user, its port or its secret with the agents";
assert must (!(lib.hasInfix "chown" worker.scripts.secret))
  "the T3 Code worker's secret belongs to somebody else than root";
assert must ((shares.lososInternal.t3code.worker.pname or null) == "losos-t3-worker")
  "the T3 Code machine's disk of tools has no worker on it";
assert must ((told shares).LOSOS_T3CODE == "1" && (told shares).LOSOS_T3CODE_BLOCKED == "")
  "lososd does not know of the T3 Code machine, so the Machines page cannot show it";
assert must (units alone == [ ] && (told alone).LOSOS_T3CODE_BLOCKED == "sharing")
  "a box with sharing off runs the T3 Code machine, or does not say that sharing is what is missing";
true
