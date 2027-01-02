# What the sharing switch starts on the published systems
# (modules/docker/swarm-side.nix), part of nix/tests/edgeless-eval.nix: no VM,
# so CI's eval job checks it. nix/tests/kindashared.nix and
# nix/tests/sharing-toggle.nix boot it.
{
  lib,
  must,
  extendStock,
  extendEdgeless,
  # nixosConfigurations.edge-gateway.
  gateway,
}:
let
  box =
    extend: losos:
    (extend {
      modules = [ { losos = lib.mapAttrs (_: lib.mkForce) losos; } ];
    }).config;
  shares = {
    hostName = "kitchenbox";
    sharingLocally = true;
  };
  off = box extendStock { hostName = "kitchenbox"; };
  on = box extendStock shares;
  alone = box extendEdgeless shares;
  unnamed = box extendStock { sharingLocally = true; };

  units = config: config.systemd.services;
  runs = config: name: (units config) ? ${name};
  told = config: (units config).lososd.environment;
in
assert must (
  !(runs off "losos-hivemind") && !(runs off "losos-volumes") && !(told off ? LOSOS_SWARM_BOX)
) "a box that shares nothing runs hivemind or takes part in a Swarm";
assert must (!(off.environment.etc ? "losos/swarm-side")) "a box that shares nothing is in a Swarm";
assert must (
  runs on "losos-hivemind" && runs on "losos-volumes" && on.environment.etc ? "losos/swarm-side"
) "losos.sharingLocally does not turn on hivemind and the Swarm";
assert must (
  off.system.preSwitchChecks ? losos-swarm-off && !(on.system.preSwitchChecks ? losos-swarm-off)
) "turning sharing off does not leave the Swarm before the switch";
assert must (
  runs on "losos-app-pool" && runs on "losos-app-pool-tend" && !(runs off "losos-app-pool")
) "the apps' files are not kept in the pool exactly while the box shares";
# Checks run in the order of their names, so the files come home first.
assert must (
  off.system.preSwitchChecks ? losos-app-pool
  && !(on.system.preSwitchChecks ? losos-app-pool)
  && "losos-app-pool" < "losos-swarm-off"
) "turning sharing off does not bring the apps' files home before it leaves the Swarm";
assert must (runs on "losos-swarm-gateway") "a sharing box does not look for its gateway's Swarm";
assert must (runs on "losos-swarm-drain") "a sharing box does not leave its Swarm when it stops";
assert must (
  runs alone "losos-hivemind" && (told alone).LOSOS_SWARM_BOX == "kitchenbox"
) "an edgeless box that shares does not form a Swarm with its paired boxes";
assert must (!(runs alone "losos-swarm-gateway")) "an edgeless box waits for a gateway";
assert must (
  runs on "losos-storage-pool" && on.systemd.timers ? losos-storage-pool
) "a sharing box does not ask its gateway which boxes share with it";
assert must (
  !(runs off "losos-storage-pool") && !(runs alone "losos-storage-pool")
) "a box that shares nothing, or has no gateway, asks for a storage pool";
assert must (
  !(told unnamed ? LOSOS_SWARM_BOX)
) "a box that still has the name every box starts with takes part in a Swarm";
assert must (
  runs gateway "losos-mesh-swarm" && runs gateway "losos-mesh-open"
) "the edge gateway does not manage a Swarm that is open to its network";
true
