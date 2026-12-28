# ./t3code-edge.nix for the unit T3 Code runs in (modules/edge-t3code/):
# whoever is signed in has a shell in it. True, or a throw that says what
# is lost. ../t3code-edge.nix tries each of these for real.
{
  lib,
  must,
  config,
  without,
}:
let
  unit = config.systemd.services.losos-t3code;
  held = unit.serviceConfig;
  status = config.systemd.services.losos-t3code-status.serviceConfig;

  # The part of a bind before its colon: what of the edge is shown.
  source = bind: lib.head (lib.splitString ":" bind);
  shown = map source held.BindReadOnlyPaths;
  allowed = [
    "/run/losos-t3code"
    "/etc/passwd"
    "/etc/group"
  ];
  closed = import ../../../modules/edge-private-nets.nix;
in
assert must (held.User == "losos-t3code" && held.CapabilityBoundingSet == "" && held.NoNewPrivileges)
  "T3 Code on the edge runs as another user, or with a way to more rights";
assert must (
  held.NetworkNamespacePath == "/run/netns/losos-t3code"
  && lib.elem "losos-t3code-net.service" unit.bindsTo
) "T3 Code on the edge shares the edge's network: its loopback services and the boxes' tunnels";
assert must (lib.elem "169.254.0.0/16" closed && lib.elem "10.0.0.0/8" closed)
  "what an edge lets out reaches a cloud's metadata address or a private network";
assert must (
  unit.confinement.enable && held.RootDirectory != "" && held.ReadOnlyPaths == [ "+/" ]
) "T3 Code on the edge sees the edge's files";
assert must (lib.all (path: lib.hasPrefix "/nix/store/" path || lib.elem path allowed) shown)
  "T3 Code on the edge is shown more of it than it needs: ${toString shown}";
assert must (held.BindPaths == [ "/var/lib/losos-t3code:/home/coder" ])
  "T3 Code on the edge may write outside its home: ${toString held.BindPaths}";
assert must (held.PrivateUsers && held.PrivatePIDs && held.PrivateDevices && held.RestrictNamespaces)
  "T3 Code on the edge sees other processes, users or devices";
assert must (!held.BindLogSockets) "T3 Code on the edge can write lines of its own into the journal";
assert must (held.StandardOutput == "null")
  "T3 Code's output, with the sign-in code and a pairing code, goes to the edge's journal";
assert must (!(status ? User) && status.PrivateNetwork && status.CapabilityBoundingSet == "")
  "T3 Code's status is not written by root alone, or its writer can do more than write it";
assert must (!(without.systemd.services ? losos-t3code)) "an edge with T3 Code off still runs it";
true
