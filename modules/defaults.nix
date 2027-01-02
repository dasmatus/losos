# Project defaults: the wiring that points losos.* options at this flake's own
# outputs, plus the one enable flag that is not user-tunable from the SPA.
#
# Nothing here is a user preference. The tunable values — sharing, deployment
# modes, hostname, https, gpu, ports, proxy, the mesh toggles — live in
# modules/overrides.nix, which lososd rewrites from the settings page. If a
# value can be changed from the admin UI, it does not belong in this file.
#
# mkDefault, not a bare value: these are defaults, and at normal priority they
# collide with the documented escape hatches — setting
# `losos.backend.package = null` to run without a control plane produced
# "conflicting definition values" instead of a backend-less system.
{ self, lib, ... }:

let
  pkgs' = self.packages.x86_64-linux;
in
{
  imports = [ ./fresh-packages.nix ];

  # LosOS Repos, the box's Git server (modules/repos.nix), is on by default.
  losos.repos.enable = lib.mkDefault true;
  # LosOS Cloud (modules/cloud.nix). Off in the bare option set, so a VM
  # test that imports the identity routes without the service gets neither.
  losos.cloud.enable = lib.mkDefault true;
  # The local copy of the binary caches on /persist (modules/cache.nix). Off
  # in the bare option set because the installer medium imports cache.nix too
  # and has no /persist of its own to keep it on.
  losos.cache.local.enable = lib.mkDefault true;

  # The Rust control plane (lososd + the losos-ctl facade) and the static admin
  # SPA the front vhost serves, so the admin endpoint works out of the box.
  losos.backend.package = lib.mkDefault pkgs'.losos-ctl;
  losos.backend.plugins = lib.mkDefault pkgs'.losos-plugins;
  # The backup's copies of running services' tables (modules/copy-db.nix).
  lososInternal.copyDb = lib.mkDefault pkgs'.losos-copy-db;
  # hivemind, box-to-box sync of people's files (modules/hivemind.nix).
  losos.hivemind.package = lib.mkDefault pkgs'.losos-hivemind;
  # Docker volumes with copies on paired boxes (modules/volumes.nix).
  losos.docker.volumes.package = lib.mkDefault pkgs'.losos-volumes;
  # LosOS Sheets ships inside the backend package (modules/sheets.nix).
  losos.sheets.enable = lib.mkDefault true;
  # Rootless Docker per account (modules/docker.nix).
  losos.docker.enable = lib.mkDefault true;
  # What rented virtual machines run in (modules/docker/machines.nix).
  lososInternal.machineImage = lib.mkDefault pkgs'.losos-image-machine;
  # Runs the agents of the edge's T3 Code (modules/t3code/tools.nix).
  lososInternal.t3code.worker = lib.mkDefault pkgs'.losos-t3-worker;
  # The server beside storage this box sold (modules/docker/storage.nix).
  lososInternal.storageImage = lib.mkDefault pkgs'.losos-image-rest-server;
  # LosOS Forum and the blogs ship inside the backend package too
  # (modules/forum.nix).
  losos.forum.enable = lib.mkDefault true;
  losos.ci.pm = lib.mkDefault pkgs'.pm;
  # LosOS Repos keeps every repository in a speedrun store (modules/repos.nix).
  losos.repos.speedrun = lib.mkDefault pkgs'.speedrun;
  losos.ci.pmPlugin = lib.mkDefault pkgs'.losos-ci-pm-plugin;
  losos.admin.ui = lib.mkDefault pkgs'.losos-admin-ui;
  # The owner's handbook the same vhost serves at /handbook/.

  # The box's coding agent CLI (modules/configuration.nix), in place of the
  # Node-based agent stack.
  losos.admin.handbook = lib.mkDefault pkgs'.losos-handbook;
  losos.lab.ordering.enable = lib.mkDefault false;

  # The appliance side of the master proxy.
  losos.edgeGateway.registrar.package = lib.mkDefault pkgs'.losos-registrar;
}
