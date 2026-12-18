# The binary caches the appliance substitutes from, and the local copy of
# them the box keeps on /persist.
#
# Imported by BOTH systems. A substituter the target only learns about once it
# is installed does nothing for the install itself, which is where the time
# goes: the install closure carries the LosOS packages and the workload images,
# which cache.nixos.org cannot serve, and with nothing serving them a fresh
# install *builds* them on a repurposed mini-PC.
#
# WHAT FILLS THE LOSOS CACHE. `.github/workflows/ci.yml` publishes signed GHCR
# artifacts through .github/actions/proxy-push after each build job. Those are
# exactly the paths cache.nixos.org cannot serve, because this flake builds
# them. `losos-ghcr-cache` (tools/losos-ghcr-cache.py, 127.0.0.1:8787 by
# default) speaks Nix's binary-cache protocol and pulls one artifact with oras
# when Nix asks for it. It can also run on a VPS/edge (`losos.cache.ghcr.*`)
# as a shared GHCR-backed proxy.
#
# THE LOCAL COPY (losos.cache.local, on the box only). /nix is on /persist, so
# a path the box has is never fetched again while it stays in the store. But
# the 04:30 clean-up (modules/updates.nix) deletes everything no generation
# refers to, and that includes the compilers, archivers and other build-time
# inputs the 03:00 rebuild fetched to build this box's own derivations. The
# next night fetches them again, from the internet, every night. So every Nix
# download on the box goes through `losos-nix-cache`, an nginx of its own on
# 127.0.0.1:8790 that asks the peers and upstreams in order and keeps each
# answer under /var/cache/losos-nix-cache. /var is persisted whole
# (modules/impermanence.nix), so the copy outlives the 00:07 restart and the
# GC both, and nginx's cache manager holds it to `maxSize` and `minFree`,
# least recently used first. The proxy is losos-project/common's nix-cache
# module (losos.common.nixCache), given losos.cache.local's values here.
#
# Trust does not move. nginx stores and returns upstream bytes unchanged; the
# narinfo signatures cover the store path, NAR hash, size and references, and
# Nix verifies them against nix.settings.trusted-public-keys exactly as it did
# when it talked to cache.nixos.org itself. A wrong or missing signature is
# refused on the box, whoever served it (nix/tests/nix-cache.nix proves both).
#
# Its own nginx and not a server in the front one (modules/containers.nix):
# a typo in a cache location must not take the admin UI down with it, and an
# unprivileged user with nothing but a cache directory is all this needs.
# Loopback always (this port is not one the tunnel forwards, so unlike the
# front vhost's lanOnly guard, 127.0.0.1 here really is the box); private
# LAN addresses only with shareOnLan, minus the mesh's pod network like
# lanOnly (modules/lan-only.nix).
{
  lib,
  pkgs,
  config,
  ...
}:

let
  cfg = config.losos.cache;
  inherit (cfg) local;
  enabled = cfg.substituters != [ ];
in
{
  imports = [ "${import ../nix/common.nix}/modules/nix-cache" ];

  losos.common.nixCache = lib.mkIf local.enable {
    enable = true;
    inherit (local)
      port
      maxSize
      minFree
      upstreams
      peers
      shareOnLan
      ;
    lanDeny = [ "10.42.0.0/16" ];
  };

  assertions = [
    # A substituter with no key is worse than no substituter: nix declines the
    # signature, silently falls back to building from source, and the
    # operator sees "the install is still slow" rather than an error.
    {
      assertion = enabled -> cfg.trustedPublicKeys != [ ];
      message =
        "losos.cache.substituters is set but losos.cache.trustedPublicKeys is empty. "
        + "Nix would refuse the signatures and build from source anyway, which is "
        + "the slow install the cache exists to avoid.";
    }
  ];

  nix.settings = lib.mkMerge [
    (lib.mkIf (enabled || local.enable) {
      extra-trusted-public-keys = cfg.trustedPublicKeys;
      connect-timeout = 5;
      # `fallback = false` is Nix's default, spelled out so nobody "fixes"
      # it into true: a substitute that downloads but fails to check (a
      # corrupt NAR, a signature that does not verify) is an error, not a
      # silent rebuild from source. A cache *miss* is different — Nix just
      # asks the next substituter in line.
      fallback = false;
      always-allow-substitutes = true;
      # flake.nix carries the same cache in its `nixConfig`, and Nix asks y/N
      # for every setting there on first evaluation. Answering no — the
      # default, and what an unattended install gets — drops the substituter,
      # so the install the cache exists to make fast builds from source
      # instead. On: the question is never asked, and every user gets the
      # flake's settings, which an untrusted user is otherwise refused
      # ("ignoring untrusted flake configuration setting"). /etc/nix/nix.conf
      # is read by each client, daemon or not.
      accept-flake-config = true;
      # `accept-flake-config` is a flakes-only setting, and nixpkgs validates
      # the generated nix.conf at build time with `nix config show`: a setting
      # whose feature the same file does not enable fails the whole system with
      # "Ignoring setting 'accept-flake-config' because experimental feature
      # 'flakes' is not enabled". The box evaluates flake refs for every
      # rebuild (`nixos-rebuild --flake`), so they are on for every user, not
      # only for whichever caller remembers the flag.
      experimental-features = [
        "nix-command"
        "flakes"
      ];
      # A user who is in allowed-users but not trusted-users may pass as a
      # substituter only a URL listed here (nix.conf(5)); anything else is
      # answered with "ignoring untrusted substituter … you are not a trusted
      # user". Naming the GHCR proxy lets every user substitute from it —
      # including through the flake above — without making anyone a trusted
      # user, which is equivalent to root.
      trusted-substituters = cfg.substituters;
    })
    # The installer medium, and a box with the local copy off, prepend the LosOS
    # GHCR proxy. extra-* keeps nixpkgs' cache.nixos.org (mkAfter) so the bulk
    # of any closure substitutes instead of building on a live medium.
    (lib.mkIf (enabled && !local.enable) {
      extra-substituters = cfg.substituters;
    })
    # The box asks only its local copy, which asks everyone else
    # (losos.common.nixCache sets nix.settings.substituters). The LosOS
    # caches are not listed again: every path the proxy misses would be
    # asked twice.
  ];

  # Nix speaks its ordinary binary-cache HTTP protocol. On a cache miss this
  # service uses oras to pull the matching per-store-path OCI artifact from
  # GHCR, rewrites only the unsigned URL field in narinfo, and serves the NAR
  # locally. Nix still verifies the original narinfo signature.
  # VPS preset: zero-setup ephemeral, on-demand proxy.
  losos.cache.ghcr = lib.mkIf cfg.ghcr.vps {
    ephemeral = lib.mkDefault true;
    socketActivation = lib.mkDefault true;
    host = lib.mkDefault "0.0.0.0";
    openFirewall = lib.mkDefault true;
  };

  systemd.services.losos-ghcr-cache = lib.mkIf enabled {
    description = "Local GHCR-backed Nix binary cache";
    wantedBy = lib.optionals (!cfg.ghcr.socketActivation) [ "multi-user.target" ];
    after = [ "network.target" ];
    path = [ pkgs.oras ];
    environment = {
      LOSOS_GHCR_CACHE = "ghcr.io/dasmatus/losos/nix-cache";
      LOSOS_GHCR_CACHE_HOST = cfg.ghcr.host;
      LOSOS_GHCR_CACHE_PORT = toString cfg.ghcr.port;
      # Keep the staging cache on the live filesystem. On the installer ISO
      # /mnt/persist is not mounted yet, and disko mounts the target over /mnt
      # mid-install, which would hide a cache kept there and force nixos-install
      # to refetch everything. The lasting copy lives in losos-nix-cache on the
      # installed box. Ephemeral mode uses a tmpfs runtime directory.
      LOSOS_GHCR_CACHE_DIR =
        if cfg.ghcr.ephemeral then "/run/losos-ghcr-cache" else "/var/cache/losos-ghcr-cache";
    }
    # Behind the local copy this is only a staging area between the narinfo
    # and the NAR request: losos-nix-cache keeps the lasting copy, under its
    # size cap, so an artifact here is dropped after an hour.
    // lib.optionalAttrs local.enable {
      LOSOS_GHCR_CACHE_KEEP_SECONDS = "3600";
    };
    serviceConfig = {
      ExecStart = "${pkgs.python3}/bin/python3 ${../tools/losos-ghcr-cache.py}";
      Restart = "on-failure";
      RestartSec = 3;
    }
    // lib.optionalAttrs cfg.ghcr.ephemeral {
      RuntimeDirectory = "losos-ghcr-cache";
      RuntimeDirectoryMode = "0755";
      # Ephemeral: no persistent cache dir needed.
    }
    // lib.optionalAttrs cfg.ghcr.socketActivation {
      # Socket-activated: systemd holds the listening socket.
      StandardInput = "null";
    };
  };

  systemd.sockets.losos-ghcr-cache = lib.mkIf (enabled && cfg.ghcr.socketActivation) {
    description = "Socket for the GHCR-backed Nix binary cache";
    wantedBy = [ "sockets.target" ];
    socketConfig = {
      ListenStream =
        if cfg.ghcr.host == "0.0.0.0" then
          toString cfg.ghcr.port
        else if cfg.ghcr.host == "127.0.0.1" || cfg.ghcr.host == "localhost" then
          "127.0.0.1:${toString cfg.ghcr.port}"
        else
          "${cfg.ghcr.host}:${toString cfg.ghcr.port}";
      Accept = false;
    };
  };

  networking.firewall.allowedTCPPorts = lib.mkIf (enabled && cfg.ghcr.openFirewall) [
    cfg.ghcr.port
  ];

  systemd.services.losos-nix-cache.wants = lib.mkIf (local.enable && enabled) [
    "losos-ghcr-cache.service"
  ];
}
