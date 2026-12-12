# The published box must not bake an edge host into discovery or into the
# tunnel. A URL default coming back (register.dasmat.us, edge.losos.cfd, or
# any other) is the bug this check exists for: the box finds its edge over
# mDNS, and an explicit registrarUrl is only an opt-in override.
#
# Two halves, neither a VM:
#   * the install configuration's merged values and lososd's environment;
#   * a grep of the files that used to carry a fallback host.
{
  pkgs,
  config,
  src,
}:

let
  must = cond: msg: if cond then true else throw "nix/tests/no-hardcoded-edge.nix: ${msg}";
  env = config.systemd.services.lososd.environment or { };
in
assert must (config.losos.edgeGateway.registrarUrl == null)
  "losos.edgeGateway.registrarUrl defaults to ${toString config.losos.edgeGateway.registrarUrl}: the box must discover its edge over mDNS, never a hardcoded host";
assert must (config.losos.edgeGateway.tunnelEndpoint == null)
  "losos.edgeGateway.tunnelEndpoint defaults to ${toString config.losos.edgeGateway.tunnelEndpoint}: the tunnel endpoint comes from the mDNS advert, never a baked-in host";
assert must (!(env ? LOSOS_EDGE_URL))
  "lososd has LOSOS_EDGE_URL=${env.LOSOS_EDGE_URL or ""}: that is the configured probe, and with no override it must be unset so the scan does not dial a host";
assert must (!(env ? LOSOS_EDGE_TUNNEL))
  "lososd has LOSOS_EDGE_TUNNEL=${env.LOSOS_EDGE_TUNNEL or ""}: that is the configured tunnel, and with no override it must be unset";
assert must (!(env ? LOSOS_REGISTRAR_URL) || env.LOSOS_REGISTRAR_URL == "")
  "lososd has LOSOS_REGISTRAR_URL=${env.LOSOS_REGISTRAR_URL or ""} on the published box, which does not enrol with an edge until the owner turns the tunnel on and an edge is found";

pkgs.runCommand "losos-no-hardcoded-edge"
  {
    inherit src;
    nativeBuildInputs = [ pkgs.jq ];
  }
  ''
    set -eu
    fail=0
    options="$src/modules/options.nix"
    check="$src/nix/demo/live-edge/check.ts"
    fixture="$src/admin-ui/app/tests/fixtures/options.json"

    if awk '
      /edgeGateway\.registrarUrl = lib.mkOption/ { inopt=1 }
      inopt && /edgeGateway\.[a-zA-Z]+ = lib.mkOption/ && !/edgeGateway\.registrarUrl/ { inopt=0 }
      inopt && /default = "[^"]+"/ { print; found=1 }
      END { exit found ? 0 : 1 }
    ' "$options"; then
      echo "edgeGateway.registrarUrl still has a string default" >&2
      fail=1
    fi

    if awk '
      /edgeGateway\.tunnelEndpoint = lib.mkOption/ { inopt=1 }
      inopt && /edgeGateway\.[a-zA-Z]+ = lib.mkOption/ && !/edgeGateway\.tunnelEndpoint/ { inopt=0 }
      inopt && /default = "[^"]+"/ { print; found=1 }
      END { exit found ? 0 : 1 }
    ' "$options"; then
      echo "edgeGateway.tunnelEndpoint still has a string default" >&2
      fail=1
    fi

    if grep -nE 'default = "https://register' "$options"; then
      echo "modules/options.nix still has a register URL default" >&2
      fail=1
    fi

    if grep -nE 'argv\[2\] *\|\|' "$check"; then
      echo "nix/demo/live-edge/check.ts still falls back when no argument is given" >&2
      fail=1
    fi

    if grep -n 'register.dasmat.us' "$check"; then
      echo "nix/demo/live-edge/check.ts still names register.dasmat.us" >&2
      fail=1
    fi

    registrar_default="$(jq -r '.options[] | select(.name=="edgeGateway.registrarUrl") | .default | if . == null then "null" else tostring end' "$fixture")"
    if [ "$registrar_default" != "null" ]; then
      echo "admin-ui/app/tests/fixtures/options.json edgeGateway.registrarUrl default is $registrar_default, not null" >&2
      fail=1
    fi
    tunnel_default="$(jq -r '.options[] | select(.name=="edgeGateway.tunnelEndpoint") | .default | if . == null then "null" else tostring end' "$fixture")"
    if [ "$tunnel_default" != "null" ]; then
      echo "admin-ui/app/tests/fixtures/options.json edgeGateway.tunnelEndpoint default is $tunnel_default, not null" >&2
      fail=1
    fi

    if [ "$fail" -ne 0 ]; then
      exit 1
    fi
    echo "no hardcoded edge host in defaults or the live-edge demo fallback" > "$out"
  ''
