# The command line of a per-account Docker daemon (modules/docker.nix): the
# daemon inside rootlesskit's namespaces. The flags that matter:
# pasta copies the host's addresses in; implicit ports bind on the host;
# /etc and /run are copied up so dockerd can write its own; no bridge; the
# firewall is the namespace's own, never the host's, and nftables because
# Docker's other load balancer, IPVS, is closed to a rootless daemon. An
# overlay's packets leave room for the data path's two headers.
{
  lib,
  pkgs,
  nodeName,
  run,
  state,
}:
let
  # The engine label an edge finds a box's node by (compute windows).
  labels = account: lib.optional (account == "mesh") "--label=losos.node=${nodeName}";

  # With nftables Docker leaves turning on forwarding to whoever starts it.
  dockerd = pkgs.writeShellScript "losos-dockerd" ''
    echo 1 >/proc/sys/net/ipv4/ip_forward
    exec ${pkgs.docker}/bin/dockerd "$@"
  '';
in
account:
lib.escapeShellArgs [
  "${pkgs.rootlesskit}/bin/rootlesskit"
  "--net=pasta"
  "--port-driver=implicit"
  "--copy-up=/etc"
  "--copy-up=/run"
  "--state-dir=${run account}/rootlesskit"
  "--propagation=rslave"
  "${dockerd}"
  "--host=unix://${run account}/docker.sock"
  "--data-root=${state account}/data"
  "--exec-root=${run account}/exec"
  "--pidfile=${run account}/docker.pid"
  "--bridge=none"
  "--iptables=true"
  "--firewall-backend=nftables"
  "--ip6tables=false"
  "--default-network-opt=overlay=com.docker.network.driver.mtu=1350"
  "--exec-opt"
  "native.cgroupdriver=systemd"
  # A stack file has no word for it, so the daemon says it for all.
  "--no-new-privileges"
]
+ " "
+ lib.escapeShellArgs (import ./runtimes.nix { inherit pkgs; } ++ labels account)
