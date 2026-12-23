# losos.identity.rqlite: the Raft-replicated SQLite store behind LosOS Login
# (modules/login-rqlite.nix). Imported by modules/options-split.nix.
{ lib, config, ... }:
{
  options.losos.identity.rqlite = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Back LosOS Login sessions, second factors and OAuth grants with a local rqlite Raft-replicated SQLite node so LosOS Login can scale across Docker Swarm nodes.";
    };

    httpPort = lib.mkOption {
      type = lib.types.port;
      default = 4001;
      description = "HTTP API port for rqlite.";
    };

    raftPort = lib.mkOption {
      type = lib.types.port;
      default = 4002;
      description = "Raft consensus port for rqlite peers.";
    };

    nodeId = lib.mkOption {
      type = lib.types.str;
      default = config.networking.hostName;
      description = "Raft node identifier in the rqlite cluster.";
    };

    join = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      description = "Raft addresses (host:raftPort) of rqlite peers to join across Swarm nodes. Needs advertiseAddr.";
    };

    advertiseAddr = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "Host or IP the other rqlite nodes reach this one at. Unset, the store listens on loopback only.";
    };
  };
}
