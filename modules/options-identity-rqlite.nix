# losos.identity.rqlite: the Raft-replicated SQLite store behind LosOS Login
# (modules/login-rqlite.nix). Imported by modules/options-split.nix.
{ lib, config, ... }:
{
  options.losos.identity.rqlite = {
    # Always on now. A box that turned it off has `false` in its overrides.nix.
    enable = lib.mkOption {
      type = lib.types.anything;
      default = null;
      internal = true;
      visible = false;
      description = "Retired: LosOS Login always keeps its data in rqlite. Accepted and ignored.";
    };

    httpPort = lib.mkOption {
      type = lib.types.port;
      default = 4001;
      description = "HTTP API port for rqlite, on loopback only and behind a password and TLS.";
    };

    raftPort = lib.mkOption {
      type = lib.types.port;
      default = 4002;
      description = "Raft consensus port for rqlite peers. Opened to the network only with advertiseAddr, and then only to the certificates in peerCertificates.";
    };

    nodeId = lib.mkOption {
      type = lib.types.str;
      default = config.networking.hostName;
      description = "Name of this node in the rqlite cluster. It is kept from the first start, so renaming the box leaves it as it was.";
    };

    join = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      description = "Raft addresses (host:raftPort) of rqlite peers to join across Swarm nodes. Needs advertiseAddr, and the same rqlite-password credential as they have. A box with sign-in data of its own does not join.";
    };

    advertiseAddr = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "Host or IP the other rqlite nodes reach this one at. Unset, the store listens on loopback only. Needs peerCertificates.";
    };

    peerCertificates = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      description = "Certificates of the other rqlite nodes, the only ones let in on the node port. Each is the base64 between the BEGIN and END lines of that box's /run/losos-login-rqlite/cert.pem, as one line.";
    };
  };
}
