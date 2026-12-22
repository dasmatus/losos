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
  # hivemind, box-to-box sync of people's files (modules/hivemind.nix).
  losos.hivemind.package = lib.mkDefault pkgs'.losos-hivemind;
  # LosOS Sheets ships inside the backend package (modules/sheets.nix).
  losos.sheets.enable = lib.mkDefault true;
  # Rootless Docker per account (modules/docker.nix).
  losos.docker.enable = lib.mkDefault true;
  # What rented virtual machines run in (modules/docker/machines.nix).
  lososInternal.machineImage = lib.mkDefault pkgs'.losos-image-machine;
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

  # ── Workload images ───────────────────────────────────────────────────────
  # The OCI images the local k3s cluster runs. modules/cluster.nix lists them
  # in services.k3s.images, which symlinks each into the agent's airgap image
  # directory, so the pods run with imagePullPolicy: Never and nothing is
  # fetched from a container registry at runtime.
  #
  # They are NOT built on the appliance. An image is hundreds of MiB, and
  # system.autoUpgrade would rebuild it at 03:00 on a repurposed mini-PC with a
  # tmpfs root, three hours before the unconditional 00:07 reboot. They are
  # substituted from this project's own Nix binary cache instead — a deliberate,
  # documented relaxation of the old "nothing is pulled at runtime" claim:
  # nothing is pulled from a *container* registry, but the box does trust a
  # binary cache. If the cache is unreachable at 03:00 the rebuild fails and the
  # previous generation keeps running.
  losos.workloads.pauseImage = lib.mkDefault pkgs'.losos-image-pause;
}
