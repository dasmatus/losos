# The managed Docker plugin that reports published ports
# (backend/docker-ports, modules/docker/ports.nix), laid out as
# `docker plugin create` takes it: a root filesystem with one static program
# and the config.json that says what the plugin gets.
#
# It gets the account's Docker socket and the gate's folder, and the daemon's
# own network namespace, to read there which protocol a published port
# listens with. No capability, no device, no way to the box's firewall.
#
# The program itself is a mount from the store: Docker keeps a plugin's files
# under /var, and an installed box runs nothing from there
# (modules/hardening/var.nix).
{ pkgs, package }:
account:
let
  mount = name: description: source: destination: {
    inherit
      name
      description
      source
      destination
      ;
    type = "bind";
    options = [ "rbind" ];
    settable = null;
  };
  config = pkgs.writeText "config.json" (
    builtins.toJSON {
      description = "Opens the box's firewall for the ports containers publish";
      documentation = "https://losos.dasmat.us/in-depth/docker";
      entrypoint = [
        "/losos-docker-ports"
        "plugin"
      ];
      workdir = "/";
      interface = {
        types = [ "losos.ports/1.0" ];
        socket = "ports.sock";
      };
      network.type = "host";
      mounts = [
        (mount "program" "The plugin's program" "${package}/bin/losos-docker-ports" "/losos-docker-ports")
        (mount "docker" "The Docker whose ports it reports" "/run/losos-docker/${account}/docker.sock"
          "/docker.sock"
        )
        (mount "gate" "Where it reports them" "/run/losos-docker-ports/${account}" "/gate")
      ];
      linux.capabilities = [ ];
    }
  );
in
pkgs.runCommand "losos-docker-ports-plugin-${account}" { } ''
  mkdir -p $out/rootfs/run/docker/plugins $out/rootfs/gate $out/rootfs/etc $out/rootfs/proc $out/rootfs/dev $out/rootfs/sys
  touch $out/rootfs/losos-docker-ports $out/rootfs/docker.sock $out/rootfs/etc/hosts $out/rootfs/etc/resolv.conf
  cp ${config} $out/config.json
''
