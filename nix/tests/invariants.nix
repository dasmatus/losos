# Evaluation-time invariants of the installed system — the things that are
# cheap to break by editing a default and expensive to discover on a box
# with no shell. No VM: this check evaluates the `install` configuration
# and asserts on the merged option values, so `nix flake check --no-build`
# (CI's eval job) fails the moment one of them drifts, at zero build cost.
#
# Each entry here is a bug that was once true on main for weeks without a test
# turning red. They are asserted against the *published* flake — the one with
# no modules/install-target.nix — because that is the shape in which the
# defaults are load-bearing: it is what a `github:` upgrade URI evaluates on a
# box whose live files could not be read. (With --impure, which the nightly
# upgrade and lososd pass, the box's own install-target.nix and overrides.nix
# win; this check runs pure, so it sees neither.) A developer's checkout that
# carries an install-target.nix of its own would make the unlock-mode
# assertions read that file instead; the installer writes it onto the box.
# The keyfile half of the unlock (a baked secret) is nix/tests/install.nix's;
# the TPM half (format, enrol, reboot, unlock) is nix/tests/tpm.nix's.
{
  pkgs,
  self,
  lib,
  config,
  # The install configuration as a box that joined the mesh: the tunnel on,
  # a name of its own, losos.cluster.enable on.
  mesh,
}:

let
  must = cond: msg: if cond then true else throw "nix/tests/invariants.nix: ${msg}";

  frontRoutes = c: builtins.attrNames c.services.nginx.virtualHosts."losos-front".locations;

  gc = config.nix.gc;
  loader = config.boot.loader;
in
assert must gc.automatic
  "nix.gc.automatic is off: the self-upgrading box never frees a generation and /persist (which is /nix) fills until the 03:00 switch fails";
assert must (lib.hasInfix "--delete-older-than" gc.options)
  "nix.gc.options does not bound generation age (${gc.options}); a collector that keeps every generation collects nothing";
assert must (loader.grub.configurationLimit <= 10)
  "boot.loader.grub.configurationLimit is ${toString loader.grub.configurationLimit}: with linuxPackages_latest every nightly kernel lands in a 500 MiB ESP until the bootloader install fails";
assert must config.losos.common.bootAssessment.enable
  "boot assessment is off: a nightly generation that cannot boot stays GRUB's default, and a box with no shell never comes back";
assert must
  (lib.all (unit: lib.elem unit config.losos.common.bootAssessment.healthGate.units) [
    "lososd.service"
    "nginx.service"
  ])
  "the boot health gate does not wait for lososd and nginx (${toString config.losos.common.bootAssessment.healthGate.units}): a generation whose admin pages never come up is recorded as good";
assert must (lib.any (lib.hasPrefix "panic=") config.boot.kernelParams)
  "no panic= on the kernel command line: a kernel that panics halts the box instead of rebooting, and the try is never spent";
assert must (config.losos.common.bootAssessment.initrdTimeout != null)
  "the initrd watchdog is off: an initrd waiting for /persist forever never reboots, so GRUB never falls back";
assert must config.losos.tpm.enable
  "losos.tpm.enable is off in the published flake: the installer seals the disk key to the TPM2 wherever a chip exists, so a github: upgrade of such a box would bake a keyfile into the initrd it does not have and fail the bootloader install";
assert must (config.boot.initrd.secrets == { })
  "the TPM path declares an initrd secret (${toString (builtins.attrNames config.boot.initrd.secrets)}): the recovery keyfile exists inside /persist on that path too, and an entry here would put it on the unencrypted ESP";
assert must config.boot.initrd.systemd.tpm2.enable
  "boot.initrd.systemd.tpm2.enable is off: the initrd cannot read the sealed LUKS2 token and every boot stops at a passphrase prompt";
assert must (lib.elem "tpm2-device=auto" config.boot.initrd.luks.devices.persist.crypttabExtraOpts)
  "crypttab for `persist` has no tpm2-device=auto (${toString config.boot.initrd.luks.devices.persist.crypttabExtraOpts}): the enrolled token is never consulted";
assert must
  (lib.all (m: lib.elem m config.boot.initrd.availableKernelModules) [
    "mptspi"
    "mpt3sas"
    "vmw_pvscsi"
  ])
  "boot.initrd.availableKernelModules lacks a VMware SCSI driver (mptspi/mpt3sas/vmw_pvscsi): a VMware VM's disk is invisible in stage 1, decrypting /persist times out waiting for its device and the boot drops to an emergency shell no one can log in to";
assert must (lib.elem "--impure" config.system.autoUpgrade.flags)
  "system.autoUpgrade does not pass --impure (${toString config.system.autoUpgrade.flags}): a remote upgradeFlakeUri then evaluates the published tree without this box's install-target.nix and overrides.nix, flips a keyfile box to the TPM shape and resets every setting";
assert must
  (
    let
      release = lib.removePrefix "v" (import ../version.nix);
      stable = !(lib.hasInfix "-" release) && lib.versionAtLeast release "1.0.0";
    in
    config.losos.updates.channel == (if stable then "weekly" else "daily")
  )
  "losos.updates.channel defaults to ${config.losos.updates.channel}: boxes follow the daily channel before LosOS 1.0.0 and the weekly one from then on";
assert must (config.losos.configRepo.upstream.branch == "channel/${config.losos.updates.channel}")
  "losos.configRepo.upstream.branch is ${config.losos.configRepo.upstream.branch}, not the release channel: the box would follow a branch .github/workflows/channels.yml does not move";
assert must config.losos.configRepo.upstream.enable
  "losos.configRepo.upstream.enable is off: a box never takes a new version";
assert must (lib.hasSuffix "#install" config.losos.upgradeFlakeUri)
  "losos.upgradeFlakeUri has no #install fragment (${config.losos.upgradeFlakeUri}); nixos-rebuild would look for nixosConfigurations.<hostname>, which this flake does not export";
assert must
  (lib.any (lib.hasSuffix "/bin/losos-ctl config --update") (
    lib.toList (config.systemd.services.nixos-upgrade.serviceConfig.ExecStartPre or [ ])
  ))
  "nixos-upgrade.service no longer asks lososd to follow the published tree first (losos-ctl config --update): /etc/nixos then never changes and the nightly update rebuilds the installed version forever";
assert must (!config.losos.bios && loader.grub.enable && loader.grub.efiSupport)
  "the published flake is not on the UEFI/GRUB path; the README tells owners to boot the installer in UEFI mode";
assert must (!loader.systemd-boot.enable)
  "systemd-boot is on: GRUB is the loader on both firmware types, and only GRUB counts boot assessment's tries";
assert must
  (lib.elem "persistentSourcesByNumber" config.system.activationScripts.createPersistentStorageDirs.deps)
  "impermanence's createPersistentStorageDirs no longer waits for persistentSourcesByNumber: inside nixos-install's chroot there is no passwd file yet (userborn), so impermanence's chown-by-name fails on every persisted directory";
assert must
  (
    lib.hasInfix "ensure /persist/home/notshared 1000 1000 700" config.system.activationScripts.persistentSourcesByNumber.text
    && lib.hasInfix "ensure /persist/etc/keys 0 0 0755" config.system.activationScripts.persistentSourcesByNumber.text
  )
  "persistentSourcesByNumber does not pre-create the persisted directories by numeric id (a home as its owner with its homeMode, a plain directory as root 0755)";
assert must
  (
    lib.head config.nix.settings.substituters
    == "http://127.0.0.1:${toString config.losos.cache.local.port}"
  )
  "the box does not substitute through its local copy first (${toString config.nix.settings.substituters}): every nightly rebuild downloads again what the 04:30 clean-up deleted";
assert must
  (config.systemd.services ? losos-nix-cache && config.systemd.services ? losos-ghcr-cache)
  "the local copy (losos-nix-cache) or the GHCR helper behind it (losos-ghcr-cache) is not on the box";
assert must
  (lib.all (u: lib.elem u config.losos.cache.local.upstreams) [
    "https://cache.nixos.org"
    "http://127.0.0.1:${toString config.losos.cache.ghcr.port}"
  ])
  "the local copy does not ask cache.nixos.org and the GHCR helper (${toString config.losos.cache.local.upstreams}): the LosOS packages and images would be built on the box";
assert must
  (lib.elem "/var" (map (d: d.directory) config.environment.persistence."/persist".directories))
  "/var is not persisted whole: the local copy in /var/cache/losos-nix-cache would vanish at the 00:07 restart";
assert must (lib.any (lib.hasPrefix "losos-1:") config.nix.settings.extra-trusted-public-keys)
  "no losos-1 key in nix.settings.extra-trusted-public-keys: nix declines the cache's signatures and silently builds from source, the slow install the cache exists to avoid";
assert must config.nix.settings.accept-flake-config
  "nix.settings.accept-flake-config is off: flake.nix carries the cache in its nixConfig and nix asks y/N for each setting on first evaluation, defaulting to no (libflake/config.cc), so an unattended install drops the proxy and builds the install closure from source";
assert must
  (
    !config.nix.settings.accept-flake-config
    || lib.elem "flakes" config.nix.settings.experimental-features
  )
  "nix.settings.accept-flake-config is on without \"flakes\" in nix.settings.experimental-features: nixpkgs validates the generated nix.conf with 'nix config show' at build time, and a flakes-only setting whose feature the same file does not enable fails the system with \"Ignoring setting 'accept-flake-config' because experimental feature 'flakes' is not enabled\"";
assert must (config.nix.settings.trusted-substituters == config.losos.cache.substituters)
  "nix.settings.trusted-substituters is ${toString config.nix.settings.trusted-substituters}, not losos.cache.substituters: a user in allowed-users but not trusted-users is answered 'ignoring untrusted substituter' and cannot use the GHCR proxy the flake advertises";
assert must
  (
    let
      lists = config.losos.cache.substituters ++ config.losos.cache.local.upstreams;
    in
    lib.all (u: !(lib.hasInfix "losos.dasmat.us" u)) lists
  )
  "a substituter or local-cache upstream names losos.dasmat.us: the GitHub Pages copy is no longer a substituter, and asking it costs a round trip before every miss";
assert must (config.losos.edgeGateway.registrarUrl == null)
  "losos.edgeGateway.registrarUrl defaults to ${toString config.losos.edgeGateway.registrarUrl}: the box discovers its edge over mDNS, never a hardcoded host";
assert must (config.losos.edgeGateway.tunnelEndpoint == null)
  "losos.edgeGateway.tunnelEndpoint defaults to ${toString config.losos.edgeGateway.tunnelEndpoint}: the tunnel comes from the mDNS advert, never a baked-in host";
assert must (!(config.systemd.services.lososd.environment ? LOSOS_EDGE_URL))
  "lososd probes LOSOS_EDGE_URL=${
    config.systemd.services.lososd.environment.LOSOS_EDGE_URL or ""
  } on the published box: that must be unset so discovery is mDNS only";
assert must (lib.elem config.system.build.nixos-rebuild config.systemd.services.lososd.path)
  "nixos-rebuild is not on lososd's unit path: systemd-run resolves the rebuild command against the caller's PATH, so every Apply, storage-mode change and factory reset fails before the rebuild unit exists";
assert must (lib.any (p: lib.getName p == "xz") config.systemd.services.losos-cloud.path)
  "xz is not on losos-cloud's unit path: packed Office documents are tar.xz made by the xz binary, so New document, New presentation and New template fail with 400";
assert must (!(config.systemd.services.lososd.serviceConfig.MemoryDenyWriteExecute or false))
  "lososd runs with MemoryDenyWriteExecute: Wasmtime cannot make its compiled plugins executable, lososd exits at start and restarts forever, and every /api/ request on the installed box answers 502";
assert must ((config.systemd.services.lososd.serviceConfig.ProcSubset or "all") != "pid")
  "lososd runs with ProcSubset=pid: that hides /proc/devices and /proc/mounts, lvm2's vgs exits 4 without them, and every `losos-ctl grow` (the Storage pane's Use reserve) fails at its first step";
assert must
  (
    lib.elem "/repos/" (frontRoutes config)
    && lib.elem "/git/" (frontRoutes config)
    && config.systemd.services ? losos-repos
    && lib.elem "losos-git.service" config.systemd.services.losos-repos.aliases
  )
  "LosOS Repos is not on the box: no /repos/ route (or its legacy /git/ twin) on the front vhost or no losos-repos.service, so the configuration repository has nowhere to go and the nightly update stops following main";
assert must (mesh.losos.docker.enable && mesh.systemd.services ? losos-mesh-join
  && mesh.losos.cluster.serverAddr == "https://edge.losos.cfd:2377" && !(lib.hasInfix " mesh" mesh.systemd.services.losos-docker-ports.serviceConfig.ExecStart))
  "a mesh box must enable losos.docker, provide losos-mesh-join.service, default serverAddr to the edge Swarm manager on :2377, and open no port an edge's Swarm publishes (modules/docker/ports.nix)";
assert must (lib.elem 2377 mesh.networking.firewall.allowedTCPPorts
  && lib.elem 7946 mesh.networking.firewall.allowedTCPPorts && lib.elem 7946 mesh.networking.firewall.allowedUDPPorts
  && lib.elem 4790 mesh.networking.firewall.allowedUDPPorts
  && lib.elem 4790 mesh.networking.firewall.allowedTCPPorts
  && !(lib.elem 4789 mesh.networking.firewall.allowedUDPPorts))
  "a box that joins the mesh does not open the Docker Swarm ports (2377/tcp, 7946/tcp+udp, and 4790/tcp+udp for the encrypted overlay path) or opens the plain VXLAN port 4789: boxes cannot reach each other over the overlay, or strangers on the LAN can write into it";
assert must (import ./invariants/login-rqlite.nix { inherit lib config mesh; })
  "LosOS Login's store answers without a password or a known certificate, or a box in the mesh binds it to every address: anyone who reaches it reads or changes sign-ins";
assert must (lib.all (c: !c.services.rke2.enable && !c.services.k3s.enable && !c.virtualisation.containerd.enable) [ config mesh ])
  "a box runs a Kubernetes or a system containerd again: containers run on rootless Podman and Docker, and the mesh on Docker Swarm";
assert must
  (config.services.journald.settings.Journal.SystemMaxUse == config.losos.logs.journalMaxUse)
  "the journal is not capped at losos.logs.journalMaxUse: journald's own default lets it take up to 4 GiB of /persist, which is also /nix";
assert must
  (lib.all (rule: config.services.logrotate.settings.${rule}.enable or false) [
    "losos-audit"
    "losos-moderation"
  ])
  "lososd's audit.log or moderation.log has no logrotate rule: each is appended to for the life of the box (modules/logs.nix)";
assert import ./invariants/hardening.nix { inherit lib config must; };
assert import ./invariants/flake-sources.nix { inherit lib config must self pkgs; };
assert import ./invariants/machines.nix { inherit lib mesh must self; };
assert import ./invariants/storage.nix { inherit lib mesh must; };
assert import ./invariants/udev-rules.nix { inherit lib config must; };
assert import ./invariants/ci-image.nix { inherit lib must self; };
assert import ./invariants/installer-ssh.nix { inherit lib must self; };
# GRUB's limit is only set under `losos.bios`, which the published flake has
# off. nix/tests/install.nix boots the BIOS path and checks that half.

pkgs.runCommand "losos-invariants" { } ''
  echo "install configuration invariants hold" > $out
''
