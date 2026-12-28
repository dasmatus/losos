{
  description = "losos — stateless NixOS appliance: LosOS Cloud, LosOS Repos, mesh storage and compute on Docker Swarm, auto-upgrade, midnight reboot, TPM-or-keyfile FDE";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    # Both follow nixpkgs. They are pure Nix libraries — a module set and a
    # partitioner — so they build nothing of their own and gain nothing from a
    # separate cache, while an unfollowed input drags a second nixpkgs (and,
    # via impermanence, a whole home-manager) into flake.lock to be fetched
    # and evaluated for no benefit.
    impermanence.url = "github:nix-community/impermanence";
    impermanence.inputs.nixpkgs.follows = "nixpkgs";
    disko.url = "github:nix-community/disko";
    disko.inputs.nixpkgs.follows = "nixpkgs";

    # Pins the Rust toolchain the appliance and dev shells share
    # (nix/rust-toolchain.nix). mkRustBin keeps nixpkgs' packages cached.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # Code LosOS shares with LosOS Desktop (see its README). Its disko and
    # impermanence follow the two above, so each is imported once.
    common = {
      url = "git+https://github.com/losos-project/common?shallow=1";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.disko.follows = "disko";
      inputs.impermanence.follows = "impermanence";
    };

    # pm, the LosOS package manager (nix/pm.nix): Mesh CI starts each job's
    # containers through it and builds workflows' pm recipes with it. Its
    # source only, built here with this flake's nixpkgs. Pinned to the newest
    # master whose root Cargo.lock still agrees with its Cargo.toml: from PR
    # #55 on the lock carries wit-component 0.262 while Cargo.toml asks for
    # 0.261, so an offline build cannot resolve it. Shallow: only this
    # commit's tree is used, never pm's history (nix/check-pins.ts).
    pm.url = "git+https://github.com/losos-project/pm?ref=master&rev=30abe308587967a71ee9142915d735d784430a9e&shallow=1";
    pm.flake = false;

    # devenv is deliberately NOT a flake input. The dev environment lives in
    # devenv.nix, driven by the devenv CLI against devenv.yaml (standalone
    # mode). Wiring it through the flake instead — devenv.lib.mkShell — fails
    # under pure evaluation: devenv needs an absolute path to the project root
    # for its .devenv state directory, cannot derive one during a pure eval,
    # and asserts "devenv was not able to determine the current directory".
    # The documented escape is a devenv-root input pointing at /dev/null plus
    # a direnv hook writing $PWD into a file, which needs --impure and would
    # make CI impure too. Standalone mode has neither problem.
    #
    # The cost is a second lock: devenv.lock pins its own nixpkgs. devenv.yaml
    # pins it to the same revision as flake.lock's nixpkgs, and the two must
    # be bumped together — see the header of devenv.yaml.
  };

  # Defaults for any `nix` invocation that uses this flake. Matches CI's
  # setup-nix extra-conf and modules/cache.nix on the appliance; the proxy
  # itself is started by nix/dev-cache.sh from devenv or `nix develop`, and
  # that script parses these values out of this block — nixConfig must be a
  # set literal here (Nix's flake schema refuses a computed one), so this
  # file is the client settings' single source of truth. Keep CI's
  # extra-conf and modules/cache.nix in step by hand when one changes.
  #
  # `accept-flake-config` is not listed here on purpose: Nix reads it from
  # nix.conf *before* it applies a flake's settings (libflake/config.cc), so a
  # flake cannot switch it on for itself. modules/cache.nix sets it for the
  # appliance and the installer medium.
  #
  # Not `fallback` (Nix's default false, spelled out in modules/cache.nix so
  # nobody "fixes" it into true): a substitute that downloads but fails to
  # check is an error, not a silent rebuild from source.
  nixConfig = {
    extra-substituters = "http://127.0.0.1:8787";
    extra-trusted-public-keys = "losos-1:35OIuYFMKDrlC6yTzqivDPqNqZTMjM0l2MB89bRRreg= losos-2:Vg+zsRtKEueQbbcncDv1QcO7gOsGm7APjnkSfNz37lI=";
    connect-timeout = 5;
    always-allow-substitutes = true;
  };

  outputs =
    {
      self,
      nixpkgs,
      common,
      pm,
      rust-overlay,
      ...
    }:
    let
      system = "x86_64-linux";
      pkgs0 = nixpkgs.legacyPackages.${system};
      # Work around nixpkgs vmTools/initrdUtils omitting zlib while kmod links
      # libz.so.1 at this pin, which breaks every useBootLoader disk image.
      pkgs = pkgs0 // {
        vmTools = pkgs0.vmTools.override {
          kmod = pkgs0.kmod.overrideAttrs (old: {
            buildInputs = builtins.filter (p: (p.pname or "") != "zlib") (old.buildInputs or [ ]);
            mesonFlags = (old.mesonFlags or [ ]) ++ [ "-Dzlib=disabled" ];
          });
        };
      };
      # Rust 1.101.0 toolchains; mkRustBin leaves nixpkgs packages cached.
      rust = import ./nix/rust-toolchain.nix { inherit pkgs rust-overlay; };
      # The release this tree is, spelled like its Git tag ("v0.4.0"). CI
      # keeps the file on the newest tag; see its header.
      version = import ./nix/version.nix;
      # The module list entry for one of the box-specific files, see the
      # `install` system below: the live copy under /etc/nixos when it can be
      # read (impure evaluation on the box), else the in-tree copy when the
      # tree has one, else nothing.
      onBox =
        name:
        let
          live = /etc/nixos/modules + "/${name}";
          shipped = ./modules + "/${name}";
        in
        if builtins.pathExists live then
          [ live ]
        else
          nixpkgs.lib.optional (builtins.pathExists shipped) shipped;
    in
    {
      # Flake packages: losos-ctl (the Rust lososd daemon + losos-ctl facade),
      # losos-registrar (the master-proxy edge), losos-admin-ui (the static
      # admin SPA) and the pinned wasm packages the pages import. See
      # nix/packages.nix.
      packages.${system} =
        import ./nix/packages.nix {
          inherit pkgs rust version;
          pmSrc = pm;
        }
        # Bootable media, built off nixosConfigurations.install. Separate from
        # packages.nix because these are the only outputs that reach back into
        # `self` — they overlay the install system rather than building
        # alongside it — and because they are gigabytes: `devenv shell
        # build-media` builds everything matching `losos-disk-` and is
        # deliberately opt-in, kept out of `devenv test`.
        #
        # losos-disk-qcow2 is a DEMO medium and not the appliance: it gives up
        # full-disk encryption, the TPM and the tmpfs root, because a file
        # cannot carry a key sealed to hardware it does not have. The header of
        # nix/disk-images.nix says so at length; read it before handing the
        # image to anyone as a way to actually run this.
        // import ./nix/disk-images.nix { inherit self nixpkgs pkgs; }
        # The box CI's discovery jobs boot on Linux, macOS and Windows
        # runners (nix/tests/discovery/box.nix): test media, not a release,
        # under the `losos-disk-` prefix so `build-pkgs` leaves it to
        # `build-media discovery`.
        // {
          losos-demo = import ./nix/demo/shared-storage { inherit pkgs; };
          losos-disk-discovery-box = self.nixosConfigurations.discovery-box.config.system.build.discoveryBox;
        };

      # The dev environment is devenv.nix, entered with `devenv shell` (see
      # devenv.yaml). This devShell exists so a bare `nix develop` still
      # resolves for anyone without the devenv CLI, and so `nix develop -c`
      # keeps working in scripts.
      #
      # It carries the toolchain ONLY — no scripts, no hooks, no shell UX.
      # That is the point: it cannot drift from devenv.nix in any way that
      # matters, because the things worth drifting (the lint/test/build
      # commands, which must be byte-identical between CI and a developer)
      # live in exactly one place, devenv.nix, and are not duplicated here.
      devShells.${system} =
        let
          # lld as the linker, ccache and sccache in front of the compilers
          # — the same stdenv nix/packages.nix builds the crates with, so
          # `cargo` in either shell links and caches the way `nix build`
          # does. The stdenv carries ccache and lld (so `cc` on PATH is
          # both); `env` carries sccache. See the header of
          # nix/fast-build.nix for what each tool buys and for the one
          # piece (edge/vercel on Vercel) it cannot reach.
          fast = import ./nix/fast-build.nix {
            inherit pkgs;
            rustToolchain = rust.toolchain;
          };
          mkShell = pkgs.mkShell.override { inherit (fast) stdenv; };
        in
        {
          default = mkShell {
            nativeBuildInputs =
              [ rust.devToolchain pkgs.lld ]
              ++ fast.packages
              ++ [
                pkgs.bun
                pkgs.oras
              ];
            inherit (fast) env;
            # The git hooks (nix/hooks) run CI's gates before a commit
            # or a push; this shell installs them as devenv's does.
            shellHook = ''
              root=$(git rev-parse --show-toplevel 2>/dev/null || pwd)
              bun "$root/nix/hooks/install.ts"
              # shellcheck source=/dev/null
              . "$root/nix/dev-cache.sh"
              echo "Toolchain-only shell. For the scripts:"
              echo "  devenv shell      (or: direnv allow)"
            '';
          };

          # What CI lints in. Deliberately lean — no rust-analyzer, no shell
          # UX — because it is realised from scratch on every CI run
          # against a 10-minute cap. Bun and node are here for the terminal
          # client's installer, not for style: the tui job bundles
          # admin-ui/tui/install.ts into the install.mjs it publishes, and
          # tests/install.rs drives that bundle with plain node the way end
          # users run it.
          #
          # It exists so lint uses the SAME rustc as `nix build .#losos-ctl`.
          # The lint job used to run on docker.io/rust:latest, which is a
          # different and floating Rust: it went red on a tree that both this
          # flake's toolchain and the maintainer's local one call clean, which
          # is version skew, not a defect in the code. Linting with the
          # compiler you ship with is the only way that stays true, and it
          # also means an upstream Rust release cannot turn CI red on its own.
          ci = mkShell {
            nativeBuildInputs =
              [ rust.toolchain pkgs.lld ]
              ++ fast.packages
              ++ [
                pkgs.bun
                pkgs.nodejs
              ];
            inherit (fast) env;
          };
        };

      # Both systems get `self` via specialArgs: the iso system reaches
      # self.packages.${system}.losos-ctl to wire the installer binary, the
      # install system so defaults.nix can reach
      # self.packages.${system}.{losos-ctl,losos-admin-ui}.
      nixosConfigurations = {
        # Installer medium: a minimal NixOS live ISO carrying the losos
        # auto-installer (losos-install). Boot it on the target machine and run
        # `losos-install` — it finds every fixed disk, merges them into one LVM
        # volume group via disko, and installs. The ISO imports ./modules/disko.nix
        # only so the layout evaluates alongside losos.targetDrives; the format
        # actually run against the target disk comes from the flake clone the
        # installer makes at run time, not from this evaluation (see
        # disko.enableConfig below).
        iso = nixpkgs.lib.nixosSystem {
          inherit system;
          specialArgs.self = self;
          modules = [
            common.nixosModules.impermanence
            common.nixosModules.disko
            (
              {
                lib,
                modulesPath,
                pkgs,
                self,
                ...
              }:
              {
                imports = [ (modulesPath + "/installer/cd-dvd/installation-cd-minimal.nix") ];
                environment.systemPackages = [
                  pkgs.disko
                  pkgs.cryptsetup
                ];
                # The installer binary (losos-install wraps `losos-ctl install`,
                # both built from the same Rust crate). installer.nix packages
                # it; self.packages is in scope via specialArgs.
                losos.installer.package = self.packages.${system}.losos-ctl;
                losos.installer.uiPackage = self.packages.${system}.losos-admin-ui;
                # Booting the ISO runs the installer on tty1, under the boot
                # screen where it draws, which presents the firmware-mode menu
                # before destructive work.
                losos.installer.autorun = true;
                # The GitHub App problem reports sign in with: CI's Actions
                # variable LOSOS_ABRT_VAR, read only by an `--impure` build
                # (pure evaluation sees ""). The medium's installer gets it
                # as its unit's credential `report-client-id` and hands it to
                # the box it installs (modules/installer.nix,
                # modules/problems.nix). Never written in this tree.
                losos.report.clientId =
                  let
                    id = builtins.getEnv "LOSOS_ABRT_VAR";
                  in
                  lib.mkIf (id != "") (lib.mkDefault id);
                # Prebuild the admin UI into the medium.
                #
                # `losos-admin-ui` is a React/Tailwind bundle built with Bun
                # from a node_modules fetch. Without this, `nixos-install`
                # realises that derivation on the target, so a repurposed
                # mini-PC with no shell fetches packages and runs Bun as part
                # of a first install, over a network it may not have.
                # storeContents puts the finished output in the live system's
                # store, and nix copies rather than builds anything it already
                # has.
                #
                # Cheap: one small output, well inside GitHub's 2 GiB release limit.
                isoImage.storeContents = [
                  self.packages.${system}.losos-admin-ui
                  # Same argument: the handbook is a Docusaurus build, its
                  # packages and all, and belongs on the medium rather than
                  # on the target.
                  self.packages.${system}.losos-handbook
                ];
                # The default (zstd level 19, cache sized off host RAM) gets
                # OOM-killed on the former Codeberg CI runners (exit 137): the
                # container sees the host's RAM but runs under a smaller
                # cgroup limit. Level 6 + a 1 GiB cap trades a slightly
                # larger ISO for a build that fits; boot speed is unaffected.
                isoImage.squashfsCompression = "zstd -Xcompression-level 6 -mem 1G";
                # The live medium must not inherit the *target's* disk layout.
                # Left on, disko turns ./modules/disko.nix's `disko.devices`
                # into real fileSystems."/persist", boot.initrd.luks.devices
                # .persist and swapDevices entries in this ISO's own config —
                # so stage 1 waits forever for a LUKS volume that exists only
                # on the machine being installed. nix/tests/install.nix sets the
                # same guard for the same reason.
                disko.enableConfig = false;
                # No flake source is baked into the ISO: losos-install clones
                # LOSOS_FLAKE_URL (default: the public GitHub repo) into a
                # writable work dir at run time, drops in
                # modules/install-target.nix, and runs disko + nixos-install
                # against the clone. The ISO needs network for that clone —
                # and would anyway, since flake evaluation fetches nixpkgs.
              }
            )
            ./modules/options.nix
            # Both systems import this. The installer medium needs the substituter
            # as much as the installed box does: the whole cost is realising
            # the workload images during `nixos-install`.
            ./modules/cache.nix
            ./modules/disko.nix
            ./modules/installer.nix
            ./modules/installer-watch.nix
            # The medium's UEFI loader as one signable unified kernel image
            # in place of GRUB, so a firmware under Secure Boot can verify
            # it. `nix build` leaves it unsigned; CI and the release job
            # sign it in place with `losos-sign-iso` (see that module's
            # header and nix/tests/secure-boot.nix).
            ./modules/secure-boot.nix
            # LosOS and its release tag, not NixOS, on everything the medium
            # shows: boot menu, splash, volume label, console banner, host
            # name, os-release.
            common.nixosModules.branding
            ./modules/branding.nix
            ./modules/live-branding.nix
            # The boot screen, which hosts the installer: its menu, its
            # steps and how it ended on the panel under the salmon.
            ./modules/splash.nix
          ];
        };
        # Edge-prefilled installer medium: `iso` whose autorun install seals
        # the disk key to the TPM2 AND the edge this medium was built for
        # (modules/options.nix, losos.installer.tangEdge). The questions stay
        # the questions: the firmware menu still waits out its 30 s, and an
        # explicit flag an operator types onto `losos-install` outranks the
        # prefill. What the medium does not do is silently fall back: a box
        # with no chip stops with the reason, it does not install weaker
        # than the medium was built for.
        #
        # The medium's edge is `losos.edgeGateway.registrarUrl` here — what
        # `--tang-edge` with no address asks. Like LOSOS_ABRT_VAR in `iso`
        # above, an env read so a build can name it: `LOSOS_EDGE_URL` sets
        # it. Pure evaluation sees "" and leaves the URL unset (there is no
        # baked-in host), so tangEdge stays off until a bake names one.
        # Whoever bakes a medium names the edge they mean: `LOSOS_EDGE_URL`
        # in the environment of the build, the same `--impure` reading that
        # brings LOSOS_ABRT_VAR in.
        #
        # A distinct volume label and file name, for the same reason
        # nix/disk-images.nix gives for losos-disk-iso: a stick written and
        # its shell history gone still says what it installs onto.
        iso-edge = self.nixosConfigurations.iso.extendModules {
          modules = [
            (
              { lib, ... }:
              let
                url = builtins.getEnv "LOSOS_EDGE_URL";
                named = lib.hasPrefix "http://" url || lib.hasPrefix "https://" url;
              in
              {
                losos.installer.tangEdge = named;
                losos.edgeGateway.registrarUrl = lib.mkIf named (lib.mkDefault url);
                image.baseName = lib.mkForce "losos-installer-edge";
                isoImage.volumeID = lib.mkForce "LOSOS_EDGE";
              }
            )
          ];
        };
        # Edgeless installer medium: `iso` whose autorun install runs with
        # `--edgeless`, so the box it installs carries `losos.edgeless = true`
        # in its install-target.nix and never needs an edge, to unlock or to
        # run (modules/edgeless.nix, handbook/docs/in-depth/edgeless.md). The
        # fallback for a mesh that must work before the edge does: boxes find
        # each other by mDNS on their own network. The firmware menu and its
        # 30 s stay; `--tang-edge` is refused (modules/installer.nix). A
        # distinct label and file name, like `iso-edge`.
        iso-edgeless = self.nixosConfigurations.iso.extendModules {
          modules = [
            (
              { lib, ... }:
              {
                losos.installer.edgeless = true;
                image.baseName = lib.mkForce "losos-installer-edgeless";
                isoImage.volumeID = lib.mkForce "LOSOS_EDGELESS";
              }
            )
          ];
        };
        # The demo medium: its boxes know the demo's edge on Render.
        iso-demo = self.nixosConfigurations.iso.extendModules {
          modules = [ ./nix/demo/official-edge/medium.nix ];
        };
        # autoprovision: the install medium over the network, for the machine
        # with no stick. The same module set as `iso` above, PXE/iPXE boot
        # shape (kernel + initrd + squashfs store) instead of an El Torito
        # image — so no iso-specific module (live-branding, secure-boot) rides
        # along — and its autorun ends in `losos-ctl provision` (the mesh's
        # modified box configuration, from the mirror the netboot server's
        # environment names) instead of the stock install. There is no Secure
        # Boot half here: nothing signs a netboot chain, booting it is
        # deliberately what a mesh operator does, and the firmware menu
        # before any destructive work stays.
        #
        # The mirror is read at boot (LOSOS_MESH_CONFIG_URL) — a released
        # medium cannot name a mesh that does not exist yet.
        netboot = nixpkgs.lib.nixosSystem {
          inherit system;
          specialArgs.self = self;
          modules = [
            common.nixosModules.impermanence
            common.nixosModules.disko
            (
              {
                modulesPath,
                lib,
                pkgs,
                config,
                self,
                ...
              }:
              let
                lososPkgs = self.packages.${pkgs.system};
              in
              {
                imports = [ "${modulesPath}/installer/netboot/netboot.nix" ];
                # The same two the ISO carries: the installer binary, and the
                # admin UI + handbook in the store of every machine that
                # netboots (they were put there to keep the live medium off
                # the network for them; PXE is the same story).
                losos.installer.package = lososPkgs.losos-ctl;
                losos.installer.autorun = true;
                # The flavor: `losos-ctl provision`, not `install`.
                losos.autoprovision.medium = true;
                # Like `iso-edge`'s `LOSOS_EDGE_URL`: a build of this system
                # may bake its mesh's Tang server into the medium
                # (LOSOS_TANG, one or more `URL#THUMBPRINT`, comma
                # separated); `--tang` typed later outranks it, and pure
                # evaluation sees "" and keeps the option's empty default.
                # Necessarily behind the TPM2 half: `--tang` implies it.
                losos.autoprovision.tang =
                  let
                    raw = builtins.getEnv "LOSOS_TANG";
                  in
                  lib.mkIf (raw != "") (lib.mkDefault (lib.splitString "," raw));
                # The mesh boxes' keys the mirror's configuration must be
                # signed with (LOSOS_MESH_KEYS, `ed25519:<base64>`, comma
                # separated), baked like LOSOS_TANG; `--mesh-key` typed later
                # outranks them. Without any, a provision stops before disks.
                losos.autoprovision.trustedKeys =
                  let
                    raw = builtins.getEnv "LOSOS_MESH_KEYS";
                  in
                  lib.mkIf (raw != "") (lib.mkDefault (lib.splitString "," raw));
                # Like the ISO: the payload the target would otherwise fetch.
                netboot.storeContents = [
                  lososPkgs.losos-admin-ui
                  lososPkgs.losos-handbook
                ];
                # The runners' compression trade-off, for boots over a LAN.
                netboot.squashfsCompression = "zstd -Xcompression-level 6 -mem 1G";
                # The clean-up comment of `iso`'s `disko.enableConfig` above
                # applies here in full: no target layout in the ramdisk.
                disko.enableConfig = false;
                # Everything to hand a PXE/iPXE client: kernel, initrd, the
                # command line with the toplevel's init, and a boot.ipxe
                # naming a server the operator fills in.
                system.build.netbootImage =
                  let
                    cmdline = pkgs.writeText "cmdline" "init=${config.system.build.toplevel}/init ${toString config.boot.kernelParams}";
                    ipxe = pkgs.writeText "boot.ipxe" ''
                      #!ipxe
                      # LosOS autoprovision. Serve this directory over http and
                      # PXE to it; replace SERVER with the host. The installer
                      # shows its menu on the console before touching disks.
                      echo LosOS autoprovision - reading the mesh's configuration
                      kernel http://SERVER/bzImage init=${config.system.build.toplevel}/init ${toString config.boot.kernelParams}
                      initrd http://SERVER/initrd
                      boot
                    '';
                  in
                  pkgs.linkFarm "losos-netboot" [
                    {
                      name = "bzImage";
                      path = "${config.system.build.kernel}/${config.system.boot.loader.kernelFile}";
                    }
                    {
                      name = "initrd";
                      path = "${config.system.build.netbootRamdisk}/initrd";
                    }
                    {
                      name = "cmdline";
                      path = cmdline;
                    }
                    {
                      name = "boot.ipxe";
                      path = ipxe;
                    }
                  ];
              }
            )
            ./modules/options.nix
            ./modules/cache.nix
            ./modules/disko.nix
            ./modules/installer.nix
            common.nixosModules.branding
            ./modules/branding.nix
            ./modules/splash.nix
          ];
        };
        # The target system installed onto the machine.
        install = nixpkgs.lib.nixosSystem {
          inherit system;
          # Make the flake `self` available to modules so defaults.nix can
          # reach self.packages.${system}.{losos-ctl,losos-admin-ui}.
          specialArgs.self = self;
          modules = [
            common.nixosModules.impermanence
            common.nixosModules.disko
            # The kernel hardening modules/hardening.nix sets.
            common.nixosModules.hardening
            ./modules/options.nix
            ./modules/configuration.nix
            ./modules/cache.nix
            # HTTPS from a certificate the box generates itself. `install`
            # only: the live medium serves nothing.
            ./modules/tls.nix
            # The first-run setup routes: the certificate tls.nix generates,
            # served for download, and the facts the wizard needs before it
            # holds an admin token. Must come with containers.nix — it merges
            # its locations into that file's front vhost.
            ./modules/setup.nix
            # Where lososd keeps the appliance recovery code. One environment
            # variable, but it must be imported for the daemon to agree with
            # modules/impermanence.nix about a file that has to outlive a
            # factory reset — see that module's header.
            ./modules/recovery.nix
            # Imported by `install` only, never by `iso`: the live medium must keep
            # squashfs loadable and its module policy permissive, and hardening an
            # installer that is discarded at the end of the install protects nothing.
            ./modules/hardening.nix
            ./modules/impermanence.nix
            ./modules/disko.nix
            ./modules/boot.nix
            ./modules/boot-assessment.nix
            # losos.tpm.tang: the disk opens only with the TPM2 and a Tang
            # server on the box's own network.
            ./modules/network-unlock.nix
            # LosOS and its release tag in the boot menu, os-release and the
            # console banners.
            common.nixosModules.branding
            ./modules/branding.nix
            # The banner on tty1 that tells whoever is standing at the box
            # which address to open in a browser.
            ./modules/console.nix
            # The boot screen, which draws that same status under the logo
            # and stays up after boot.
            ./modules/splash.nix
            # The end of the launch film's score, played at power-on.
            ./modules/startup-sound.nix
            # The AI master switch and the effective flags lososd reads.
            ./modules/ai.nix
            # The model the widget builder asks, on loopback.
            ./modules/builder.nix
            # LosOS Tag, the assistant tagged in chat (`modules/tag.nix`).
            ./modules/tag.nix
            ./modules/services.nix
            ./modules/containers.nix
            ./modules/cluster.nix
            # The fscrypt policy on the shared data domain, locked and unlocked
            # off losos.sharingMyStorage.
            ./modules/fscrypt.nix
            # The credential manager: every secret of the box sealed with
            # systemd-creds in /etc/credstore.encrypted and handed to the
            # services that read it by LoadCredentialEncrypted=, so a copy of
            # /persist that leaves the machine carries ciphertext. Next to
            # fscrypt.nix because the two use the same sealing mechanism and
            # cover different halves of the same problem.
            ./modules/credentials.nix
            ./modules/daemon.nix
            # What went wrong on the box, as reports the owner may send
            # (backend/plugins/problems).
            ./modules/problems.nix
            ./modules/identity.nix
            # The admin pages' web UI as a Podman quadlet, off by default
            # (lososInternal.quadlets, nix/tests/quadlets.nix): its own
            # systemd unit, so a boot times it apart.
            ./modules/quadlets.nix
            # LosOS Chat: Synapse as the shared user while the box shares
            # its storage in a mesh, behind LosOS Login (backend/src/chat.rs).
            ./modules/chat.nix
            # Super duper secure messaging mode: SimpleX CLI beside Matrix,
            # opt-in (losos.superDuperSecureMessaging), behind LosOS Login.
            ./modules/super-duper-secure-messaging.nix
            # Calls from chat rooms and DMs: the SFU, as the shared user, which
            # forwards only frames the browsers encrypted (backend/src/calls/).
            ./modules/calls.nix
            # Backups to the owner's S3 bucket, restoring them, and the
            # boot-time wipe of an erase (backend/src/{backup,erase}.rs).
            ./modules/backup.nix
            # Apps installed from the catalogue into the box's own cluster
            # (backend/src/apps.rs): the Helm job, its shaping plugin and the
            # LAN forwards.
            ./modules/apps
            # Text inside the owner's files for the admin pages' search
            # (backend/src/textsearch/): the cloud index and the Git search.
            ./modules/search.nix
            # Memory lent to models split across boxes (losos.inference.lend,
            # off by default): a llama.cpp RPC server the edge reaches through
            # this box's tunnel.
            ./modules/inference-lend.nix
            # LosOS Cloud (backend/src/cloud/): files, calendars, contacts and
            # boards at /cloud/, and to desktop and phone apps.
            ./modules/cloud.nix
            # Office documents in the browser: the native LosOS Office
            # editors and their import path (backend/src/office/).
            ./modules/office.nix
            # LosOS Sheets: workbooks on Turso's engine with MDX cells, at /sheets.
            ./modules/sheets.nix
            # LosOS Forum and everyone's blog, at /forum/ and /blog/.
            ./modules/forum.nix
            # Its files in Windows' Network view, as an SMB share.
            ./modules/windows.nix
            # LosOS Repos, the box's Git server (backend/src/forge/).
            ./modules/repos.nix
            # LosOS Mail: Stalwart as the shared user, only while sharing.
            ./modules/mail.nix
            # Mesh CI: GitHub Actions workflows on the boxes of the mesh,
            # only while sharing (backend/src/ci/).
            ./modules/ci.nix
            # The option document and the configuration repository on LosOS
            # Git (modules/config-repo.nix, backend/src/{options,config_repo}.rs).
            ./modules/config-repo.nix
            # The option document is read through modules/config-repo.nix; the
            # mesh's configuration mirror rides the same daemon
            # (losos.autoprovision.*, backend/src/autoprovision.rs).
            ./modules/autoprovision.nix
            # modules/overrides.nix is imported through onBox below, never here.
            common.nixosModules.updates
            ./modules/updates.nix
            ./modules/logs.nix
            # Settings › Logs: the journal for the admin pages, apart from
            # lososd (backend/src/logs/).
            ./modules/log-reader.nix
            # hivemind: people's files on paired boxes (backend/hivemind-server).
            ./modules/hivemind.nix
            ./modules/defaults.nix
            ./modules/proxy.nix
            # losos.edgeless: the box with no edge at all (install-edgeless below).
            ./modules/edgeless.nix
            # An edge named by the host a box in a VM runs on.
            ./modules/edge-from-host.nix
            # The box on Tor and I2P (losos.hidden.*).
            ./modules/hidden-services.nix
          ]
          # The two files that describe *this* box rather than the appliance:
          # modules/install-target.nix (drive list, firmware mode, unlock
          # mode, written by losos-install at install time; not in the
          # published tree) and modules/overrides.nix (the settings the admin
          # UI writes through lososd; the published tree carries only the
          # defaults). A local evaluation — the installer's work dir, lososd's
          # /etc/nixos#install, the default git+file:///etc/nixos upgrade —
          # sees them in-tree. A remote upgradeFlakeUri (`github:…#install`)
          # evaluates the published tree, which has neither, and used to flip
          # a keyfile box to the TPM shape, forget its drives and firmware
          # mode, and reset every setting. So the live copies on the box are
          # preferred when they can be read: updates.nix and lososd pass
          # `--impure` to nixos-rebuild for exactly this. Under pure
          # evaluation (CI, `nix flake check`, nix/tests/invariants.nix, the
          # installer) builtins.pathExists on an absolute path is false, not
          # an error, so the in-tree file or the defaults apply as before.
          # Only one copy of each is ever imported: two would double-define
          # every option in it.
          ++ onBox "overrides.nix"
          ++ onBox "install-target.nix";
        };

      };

      # The box with no edge (losos.edgeless, modules/edgeless.nix): what
      # an `iso-edgeless` install becomes, and what `losos bfs --edge false`
      # and the checks evaluate. On a box the rebuilds still go through
      # `#install`; the switch rides in install-target.nix.
      nixosConfigurations.install-edgeless = self.nixosConfigurations.install.extendModules {
        modules = [ { losos.edgeless = true; } ];
      };

      # The master-proxy edge: Traefik (master), the QUIC tunnel server, and
      # losos-registrar (serve) on a public VPS. Exported as a module, not a
      # nixosConfiguration: the VPS flake imports this next to its own
      # hardware/bootloader config and sets losos.edgeGateway.* (a bare
      # nixosConfiguration would fail the root-fs/bootloader assertions and
      # could not be configured from outside anyway). `self` is baked in so
      # losos.edgeGateway.registrar.package resolves to this flake's registrar.
      # The edge of the two-VM LAN demo (nix/demo/edge-lan/): the edge module on a
      # QEMU VM that is also the LAN's router. `nix build
      # .#nixosConfigurations.edge-demo.config.system.build.vm` makes the
      # run script; nix/demo/edge-lan/run.ts drives it beside the installer ISO.
      nixosConfigurations.edge-demo = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          self.nixosModules.edge
          "${nixpkgs}/nixos/modules/virtualisation/qemu-vm.nix"
          ./nix/demo/edge-lan/edge-vm.nix
        ];
      };
      nixosModules.edge = {
        imports = [
          ./modules/options.nix
          ./modules/cache.nix
          ./modules/edge.nix
          ./modules/edge-credentials.nix
          ./modules/edge-vms.nix
          ./modules/edge-inference.nix
          ./modules/edge-gateway.nix
          ./modules/edge-hidden.nix
          ./modules/edge-exit.nix
          ./modules/logs.nix
        ];
        _module.args.self = self;
      };
      # The netboot test box CI's discovery jobs boot
      # (nix/tests/discovery/box.nix), as `losos-disk-discovery-box`.
      nixosConfigurations.discovery-box = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [ ./nix/tests/discovery/box.nix ];
      };

      # The edge gateway (handbook/docs/in-depth/edge-federation.md): the edge
      # module with LAN advertising, open enrolment and a runtime uplink, as a
      # VM image for a LAN that has no NixOS machine to import nixosModules.edge
      # on. `nix build .#losos-disk-edge-qcow2` images it
      # (nix/disk-images.nix); this configuration is what the image boots.
      nixosConfigurations.edge-gateway = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          self.nixosModules.edge
          ./nix/edge-gateway-vm.nix
        ];
      };

      # Run one with `nix build .#checks.x86_64-linux.<name>`. Each file says
      # at its top what it asserts. Most boot VMs, which CI never builds.
      # LosOS Office's VM tests are listed in nix/tests/office-checks.nix.
      checks.${system} = import ./nix/tests/office-checks.nix { inherit pkgs; } // {
        # The Bend law gate (nix/bend.nix): every law LAWS.bend states must
        # have a proof in PROOF.bend, or the build fails. No VM, no network.
        losos-bend-proofs =
          (import ./nix/bend.nix {
            inherit pkgs;
            src = ./.;
          }).bendProofs;
        losos-install = import ./nix/tests/install.nix { inherit pkgs common; };
        # The real installer from the branch, offline, then the installed disk
        # booted on its own (nix/tests/iso-install.nix).
        losos-iso-install = import ./nix/tests/iso-install.nix { inherit pkgs self; };
        losos-tpm-unlock = import ./nix/tests/tpm.nix { inherit pkgs common; };
        # losos.tpm.tang: the TPM2 and a Tang server on the network, the
        # recovery code at the console without one.
        losos-network-unlock = import ./nix/tests/network-unlock.nix { inherit pkgs common; };
        # losos-install --tang-edge: the edge is the box's Tang server, and
        # refuses it once the owner reports it stolen.
        losos-edge-unlock = import ./nix/tests/edge-unlock.nix { inherit pkgs common; };
        # The edge-prefilled medium (nixosConfigurations.iso-edge): the autorun
        # install starts itself on a chip and asks the medium's edge, and a
        # chip-less box stops with a reason and touches nothing disks.
        losos-installer-edge = import ./nix/tests/installer-edge.nix { inherit pkgs self; };
        losos-admin-daemon = import ./nix/tests/admin-vm.nix { inherit pkgs; };
        # LosOS Login and the admin web UI as Podman quadlets
        # (modules/quadlets.nix): both containers up and answering, and
        # each unit's start timed apart, which is what the conversion is
        # for.
        losos-quadlets = import ./nix/tests/quadlets.nix { inherit pkgs; };
        # The store's sync worker (modules/quadlets.nix), no VM, then a service
        # on docker-notshared in a VM (nix/tests/store-docker.nix).
        losos-store-quadlets = import ./nix/tests/store-quadlets.nix { inherit pkgs; };
        losos-store-docker = import ./nix/tests/store-docker.nix { inherit pkgs; };
        # The Store: the gate on add-ons, and every page while a source hangs.
        losos-store-gate = import ./nix/tests/store-gate.nix { inherit pkgs; };
        losos-store-pages = import ./nix/tests/store-pages.nix { inherit pkgs; };
        losos-edge-proxy = import ./nix/tests/edge-vm.nix { inherit pkgs; };
        losos-edge-exit = import ./nix/tests/edge-exit.nix { inherit pkgs; };
        losos-quic = import ./nix/tests/quic.nix { inherit pkgs; };
        losos-edge-lan = import ./nix/tests/edge-lan.nix { inherit pkgs; };
        # A box with no registrarUrl finds an edge over mDNS (nix/tests/mdns-discovery.nix).
        losos-mdns-discovery = import ./nix/tests/mdns-discovery.nix { inherit pkgs; };
        # Two boxes that drew one name on a LAN (nix/tests/host-name.nix).
        losos-host-name = import ./nix/tests/host-name.nix { inherit pkgs; };
        losos-edge-manage = import ./nix/tests/edge-manage.nix { inherit pkgs; };
        losos-edge-statistics = import ./nix/tests/edge-statistics.nix { inherit pkgs; };
        losos-edge-federation = import ./nix/tests/edge-federation.nix { inherit pkgs; };
        # Primary, secondary and tertiary links: two official edges, two
        # gateways in one secondary cluster, a box; failover, bans, the hold.
        losos-edge-clusters = import ./nix/tests/edge-clusters.nix { inherit pkgs; };
        losos-edge-lan-two-boxes = import ./nix/demo/edge-lan/two-boxes.nix { inherit pkgs; };
        # Two boxes and an edge gateway: nix/demo/box-edge-box/bootstrap.ts's light mode.
        losos-box-edge-box = import ./nix/demo/box-edge-box/demo.nix { inherit pkgs; };
        losos-edge-market = import ./nix/tests/market-vm.nix { inherit pkgs; };
        losos-edge-dns = import ./nix/tests/edge-dns.nix { inherit pkgs; };
        losos-box-wallet-name = import ./nix/tests/box-wallet-name.nix { inherit pkgs; };
        losos-binance-onramp = import ./nix/tests/binance-onramp.nix { inherit pkgs; };
        losos-ds-render = import ./nix/tests/design-system.nix { inherit pkgs; };
        losos-front-vhost = import ./nix/tests/front-vhost.nix { inherit pkgs; };
        losos-impermanence = import ./nix/tests/impermanence.nix { inherit pkgs common; };
        losos-cluster-leftovers = import ./nix/tests/cluster-leftovers.nix { inherit pkgs; };
        losos-hardening = import ./nix/tests/hardening.nix { inherit pkgs; commonHardening = common.nixosModules.hardening; };
        losos-time = import ./nix/tests/time.nix { inherit pkgs; };
        losos-resize = import ./nix/tests/resize.nix { inherit pkgs; };
        losos-tls = import ./nix/tests/tls.nix { inherit pkgs; };
        losos-setup = import ./nix/tests/setup.nix { inherit pkgs; };
        # The local copy of the binary caches on /persist (modules/cache.nix).
        losos-nix-cache = import ./nix/tests/nix-cache.nix { inherit pkgs; };
        losos-tour = import ./nix/tests/tour.nix { inherit pkgs; };
        losos-tour-people = import ./nix/tests/tour-people.nix { inherit pkgs; };
        losos-setup-no-js = import ./nix/tests/setup-no-js.nix { inherit pkgs; };
        losos-setup-desktop = import ./nix/tests/setup-desktop.nix { inherit pkgs; };
        # The game a long wait offers, played during a real wizard wait and a real rebuild.
        losos-wait-game = import ./nix/tests/wait-game.nix { inherit pkgs; };
        losos-identity = import ./nix/tests/identity.nix { inherit pkgs; };
        losos-login = import ./nix/tests/login.nix { inherit pkgs; };
        losos-login-rqlite = import ./nix/tests/login-rqlite.nix { inherit pkgs; };
        losos-no-js-code = import ./nix/tests/no-js-code.nix { inherit pkgs; };
        losos-login-carry = import ./nix/tests/login-carry.nix { inherit pkgs; };
        losos-login-import = import ./nix/tests/login-import.nix { inherit pkgs; };
        losos-chat = import ./nix/tests/chat.nix { inherit pkgs; };
        losos-chat-gifs = import ./nix/tests/chat-gifs.nix { inherit pkgs; };
        # The contact book, vCard in and out, and the pickers in Mail and Chat.
        losos-contacts = import ./nix/tests/contacts.nix { inherit pkgs; };
        # Super duper secure messaging mode: two people over a local SimpleX relay.
        losos-super-duper-secure = import ./nix/tests/super-duper-secure.nix { inherit pkgs; };
        losos-super-duper-secure-screens = import ./nix/tests/super-duper-secure-screens.nix { inherit pkgs; };
        # LosOS Calendar: WebCal subscriptions through the sandboxed fetcher,
        # .ics import, published feeds and an invitation answered in Mail
        # (nix/tests/calendar.nix).
        losos-calendar = import ./nix/tests/calendar.nix { inherit pkgs; };
        # Calls from chat: three people in real browsers through the box's
        # SFU, whose copy of every frame is ciphertext (nix/tests/calls.nix).
        losos-calls = import ./nix/tests/calls.nix { inherit pkgs; };
        # A call answered on any page of the box, and the bell's list.
        losos-calls-anywhere = import ./nix/tests/calls-anywhere.nix { inherit pkgs; };
        losos-calls-edge = import ./nix/tests/calls.nix { inherit pkgs; throughEdge = true; };
        # Screenshots of a booted box; the plan is read when the driver runs.
        losos-screens = import ./nix/tests/screens.nix { inherit pkgs; };
        losos-profiles = import ./nix/tests/profiles.nix { inherit pkgs; };
        losos-profile-screens = import ./nix/tests/profile-screens.nix { inherit pkgs; };
        losos-plugins = import ./nix/tests/plugins.nix { inherit pkgs; };
        losos-channels = import ./nix/tests/channels.nix { inherit pkgs; };
        # The mesh's configuration mirror, signed: two boxes, one open mirror.
        losos-mesh-config = import ./nix/tests/mesh-config.nix { inherit pkgs; };
        losos-rebuild-output = import ./nix/tests/rebuild-output.nix { inherit pkgs; };
        losos-problems = import ./nix/tests/problems.nix { inherit pkgs; };
        losos-problems-stall = import ./nix/tests/problems-stall.nix { inherit pkgs; };
        losos-hidden-services = import ./nix/tests/hidden-services.nix { inherit pkgs; };
        # The edge passes a box's TLS through unread (edge-passthrough), also to a standby.
        losos-edge-passthrough = import ./nix/tests/edge-passthrough.nix { inherit pkgs; };
        losos-edge-failover = import ./nix/tests/edge-failover.nix { inherit pkgs; };
        losos-hive-pane = import ./nix/tests/hive-pane.nix { inherit pkgs; };
        losos-design = import ./nix/tests/design.nix { inherit pkgs; };
        losos-home = import ./nix/tests/home.nix { inherit pkgs; };
        losos-search-actions = import ./nix/tests/search-actions.nix { inherit pkgs; };
        losos-person-card = import ./nix/tests/person-card.nix { inherit pkgs; };
        losos-password-rules = import ./nix/tests/password-rules.nix { inherit pkgs; };
        # The handbook at /handbook/ on the web UI's frame, desktop and phone, with and without JavaScript.
        losos-handbook = import ./nix/tests/handbook.nix { inherit pkgs; };
        # The cursor's explanations, before and after (nix/tests/hints.nix).
        losos-hints = import ./nix/tests/hints.nix { inherit pkgs; };
        losos-agents = import ./nix/tests/agents.nix { inherit pkgs; };
        losos-mesh-notice = import ./nix/tests/mesh-notice.nix { inherit pkgs; };
        # The phone's bottom bar and its sheet on a real box (nix/tests/bottom-nav.nix).
        losos-bottom-nav = import ./nix/tests/bottom-nav.nix { inherit pkgs; };
        # The typeface on the admin pages, the sign-in page and in a note.
        losos-slop-sans = import ./nix/tests/slop-sans.nix { inherit pkgs; };
        # Presentation mode: Alt+Shift+H paints Your account's secrets as
        # bars; the output holds the pull request's pictures.
        losos-presenting = import ./nix/tests/presenting.nix { inherit pkgs; };
        # The admin pages with JavaScript off, from sign-in to a rebuild.
        losos-no-js = import ./nix/tests/no-js.nix { inherit pkgs; };
        # Each person's own look: the theme and the language in the person
        # menu, a background picture each, with the pull request's pictures
        # (nix/tests/person-look.nix).
        losos-person-look = import ./nix/tests/person-look.nix { inherit pkgs; };
        # The moving pixel field behind the wizard and the shell, in both
        # themes and a person's own colour, with the pull request's pictures
        # (nix/tests/pixel-field).
        losos-pixel-field = import ./nix/tests/pixel-field { inherit pkgs; };
        # The pages as MDX: an administrator's page and stylesheet saved as
        # commits, drawn with JavaScript on and off, and the editor beside
        # the page, with the pull request's pictures (nix/tests/pages.nix).
        losos-pages = import ./nix/tests/pages.nix { inherit pkgs; };
        # Settings › Logs: the redacted journal, also while lososd is down.
        losos-logs = import ./nix/tests/logs.nix { inherit pkgs; };
        # The Mesh page while the box has paused sharing for want of an edge,
        # with the pull request's pictures (nix/tests/sharing-pause.nix).
        losos-sharing-pause = import ./nix/tests/sharing-pause.nix { inherit pkgs; };
        # kindashared: sharing with the local gateways only, refused through
        # an edge reached over the internet, paused and resumed with a real
        # gateway, with the pull request's pictures (nix/tests/kindashared.nix).
        losos-kindashared = import ./nix/tests/kindashared.nix { inherit pkgs; };
        # LosOS Diagrams on a box with LosOS Cloud: the /lab/ move, a .canvas
        # file opened and saved back, and the pull request's pictures.
        losos-diagrams = import ./nix/tests/diagrams.nix { inherit pkgs; };
        # Two people on two boxes drawing in one shared diagram at once.
        losos-diagrams-together = import ./nix/tests/diagrams-together.nix { inherit pkgs; };
        losos-network-wait = import ./nix/tests/network-wait.nix { inherit pkgs; };
        losos-app-sign-in = import ./nix/tests/app-sign-in.nix { inherit pkgs; };
        losos-graphql = import ./nix/tests/graphql.nix { inherit pkgs; };
        losos-graphql-pages = import ./nix/tests/graphql-pages.nix { inherit pkgs; };
        # Your apps: Chromium on a laptop asks the box for an app, watches it
        # written, uses it and saves it, keeps every screen (app-builder.nix).
        losos-app-builder = import ./nix/tests/app-builder.nix { inherit pkgs; };
        losos-mail = import ./nix/tests/mail.nix { inherit pkgs; };
        losos-mail-screens = import ./nix/tests/mail.nix {
          inherit pkgs;
          screens = true;
        };
        # OpenPGP in Mail: keys made in the browser, encrypted mail between
        # two people, the box's WKD, keys from an outside WKD, a keyserver and
        # Autocrypt (nix/tests/mail-pgp.nix).
        losos-mail-pgp = import ./nix/tests/mail-pgp.nix { inherit pkgs; };
        # The upgrade from Stalwart 0.15 to 1.0 (nix/tests/mail-upgrade.nix).
        losos-mail-upgrade = import ./nix/tests/mail-upgrade.nix { inherit pkgs; };
        # Roles and moderation: reports, held mail, mutes and suspensions
        # across LosOS Login, lososd and Stalwart (nix/tests/moderation.nix).
        losos-moderation = import ./nix/tests/moderation.nix { inherit pkgs; };
        losos-moderation-screens = import ./nix/tests/moderation.nix {
          inherit pkgs;
          screens = true;
        };
        losos-cloud = import ./nix/tests/cloud.nix { inherit pkgs; };
        # One frame across the admin pages, LosOS Cloud and its documents, the
        # palette's keys, browser uploads and a 4.5 GiB copy over WebDAV.
        losos-cloud-shell = import ./nix/tests/cloud-shell.nix { inherit pkgs; };
        losos-live-edge-proof = import ./nix/demo/live-edge/proof.nix { inherit pkgs; };
        # How fast LosOS Cloud and LosOS Repos take files in on a two-core,
        # 4 GiB box, as numbers to compare trees by (nix/tests/upload-speed.nix).
        losos-upload-speed = import ./nix/tests/upload-speed.nix { inherit pkgs; };
        # The right-click menu on the admin page and in LosOS Cloud, with
        # the pull request's pictures (nix/tests/context-menu.nix).
        losos-context-menu = import ./nix/tests/context-menu.nix { inherit pkgs; };
        # Photos: camera details and faces, read on the box (nix/tests/cloud-photos.nix).
        losos-cloud-photos = import ./nix/tests/cloud-photos.nix { inherit pkgs; };
        losos-cloud-old-tables = import ./nix/tests/cloud-old-tables.nix { inherit pkgs; };
        # Notes on a kitchen garden vault, and the folder published as a
        # knowledge base, on and off the mesh (nix/tests/notes.nix).
        losos-notes = import ./nix/tests/notes.nix { inherit pkgs; };
        # One file through Mail, Cloud, Notes and the AI (nix/tests/apps-together.nix).
        losos-apps-together = import ./nix/tests/apps-together.nix { inherit pkgs; };
        # The box's AI: one model for every feature, and Tag's one tool loop.
        losos-assistant-models = import ./nix/tests/assistant-models.nix { inherit pkgs; };
        # Ask AI answered by the box alone, with no loops.
        losos-ask-ai = import ./nix/tests/ask-ai.nix { inherit pkgs; };
        losos-tag-ask = import ./nix/tests/tag-ask.nix { inherit pkgs; };
        losos-chat-bots = import ./nix/tests/chat-bots.nix { inherit pkgs; };
        # Two boxes sharing a note, editing it together, apart and together again.
        losos-mesh-collab = import ./nix/tests/mesh-collab.nix { inherit pkgs; };
        losos-windows = import ./nix/tests/windows.nix { inherit pkgs; };
        # Apps as Swarm stacks of notshared's Docker, with no cluster: the
        # box's own and ones in the LosOS app format (nix/tests/apps.nix).
        losos-apps = import ./nix/tests/apps.nix { inherit pkgs; };
        # A bad update rolls back; an app from before Docker moves over.
        losos-apps-update = import ./nix/tests/apps-update.nix { inherit pkgs; };
        # What an app may write into its stack stays inside its value.
        losos-app-text = import ./nix/tests/app-text.nix { inherit pkgs; };
        # Not a VM: a store MCP's quadlet in Podman's dry-run mode.
        losos-store-quadlet-text = import ./nix/tests/store-quadlet-text.nix { inherit pkgs; };
        losos-admin-ui = import ./nix/tests/admin-ui.nix {
          inherit pkgs;
          # Every option the install configuration declares: the check fails
          # on a row the Advanced pane cannot draw (tests/advanced.browser.ts).
          optionsJson = self.checks.${system}.losos-options-doc;
          # The check is the shipped package with its browser checks added.
          ui = self.packages.${system}.losos-admin-ui;
          callsPackage = self.packages.${system}.losos-ctl;
          voice = self.packages.${system}.losos-voice;
        };
        # Not a VM: the option document (nix/options-doc.nix): fails on a type the Advanced pane cannot edit.
        losos-options-doc = self.nixosConfigurations.install.config.environment.etc."losos/options.json".source;
        losos-credentials = import ./nix/tests/credentials.nix { inherit pkgs; };
        losos-credentials-update = import ./nix/tests/credentials-update.nix { inherit pkgs; };
        losos-power-cut-secrets = import ./nix/tests/power-cut-secrets.nix { inherit pkgs; };
        # hivemind: three boxes pair, a candidate reads lazily, drops its copy.
        losos-hivemind = import ./nix/tests/hivemind.nix { inherit pkgs; };
        losos-docker-accounts = import ./nix/tests/docker-accounts.nix { inherit pkgs; };
        losos-docker-limits = import ./nix/tests/docker-limits.nix { inherit pkgs; };
        losos-docker-apparmor = import ./nix/tests/docker-apparmor.nix { inherit pkgs; commonHardening = common.nixosModules.hardening; };
        losos-docker-ports = import ./nix/tests/docker-ports.nix { inherit pkgs; };
        losos-swarm-hivemind = import ./nix/tests/swarm-hivemind.nix { inherit pkgs; };
        losos-swarm-net = import ./nix/tests/swarm-net.nix { inherit pkgs; };
        losos-swarm-jobs = import ./nix/tests/swarm-jobs.nix { inherit pkgs; };
        losos-swarm-machines = import ./nix/tests/swarm-machines.nix { inherit pkgs; };
        losos-t3code = import ./nix/tests/t3code.nix { inherit pkgs; };
        losos-t3code-edge = import ./nix/tests/t3code-edge.nix { inherit pkgs; };
        losos-cloud-image = import ./nix/tests/cloud-image.nix { inherit pkgs; };
        losos-swarm-lock = import ./nix/tests/swarm-lock.nix { inherit pkgs; };
        losos-swarm-move = import ./nix/tests/swarm-move.nix { inherit pkgs; };
        losos-swarm-volumes = import ./nix/tests/swarm-volumes.nix { inherit pkgs; };
        losos-combined-storage = import ./nix/tests/combined-storage.nix { inherit pkgs; };
        losos-edge-swarm-join = import ./nix/tests/edge-swarm-join.nix { inherit pkgs; };
        losos-shared-storage = import ./nix/demo/shared-storage/demo.nix { inherit pkgs; };
        losos-erase = import ./nix/tests/erase.nix { inherit pkgs common; };
        losos-copy-db = import ./nix/tests/copy-db.nix { inherit pkgs; };
        losos-mesh-backup = import ./nix/tests/mesh-backup.nix { inherit pkgs common; };
        # Two appliances join one Swarm through an edge; no volume moves between them.
        losos-mesh-storage = import ./nix/tests/mesh-storage.nix { inherit pkgs; };
        losos-console = import ./nix/tests/console.nix { inherit pkgs common; };
        # The palette's text search: the index in its sandbox, PDFs, a changed file, Git, who may ask.
        losos-search = import ./nix/tests/search.nix { inherit pkgs; };
        # Not a VM: the Sheets module's service, socket and nginx route.
        losos-sheets = import ./nix/tests/sheets.nix {
          inherit pkgs;
          inherit (self.nixosConfigurations.install) config;
        };
        losos-sheets-carry = import ./nix/tests/sheets-carry.nix { inherit pkgs; };
        # LosOS Forum and the blogs, with a fediverse server of the test's own.
        losos-forum = import ./nix/tests/forum.nix { inherit pkgs; };
        losos-older-tables = import ./nix/tests/older-tables.nix { inherit pkgs; };
        # Not a VM: the Sheets formula engine, loaded the way the CSR page does.
        losos-sheets-wasm = import ./nix/tests/sheets-wasm.nix {
          inherit pkgs;
          sheetsWasm = self.packages.${system}.losos-sheets-wasm;
          mdxWasm = self.packages.${system}.losos-mdx-wasm;
        };
        losos-quick-actions = import ./nix/tests/quick-actions.nix { inherit pkgs; };
        # Not a VM: losos-mdx's browser package in Node, against the crate's
        # own expectations and its limits inside a wasm stack
        # (nix/tests/mdx-wasm.nix).
        losos-mdx-wasm = import ./nix/tests/mdx-wasm.nix {
          inherit pkgs;
          mdxWasm = self.packages.${system}.losos-mdx-wasm;
        };
        # The box half of models split across boxes: the RPC server as
        # `shared`, its memory cap, the lend file, the loopback owner rule
        # and the `:llm` tunnel service (nix/tests/inference-lend.nix).
        losos-inference-lend = import ./nix/tests/inference-lend.nix { inherit pkgs; };
        # The whole pay-as-you-go story on a local chain: two lending boxes,
        # a USDC escrow, a quote, a paid chat, the settle split, and the
        # refusals (nix/tests/inference-payg.nix).
        losos-inference-payg = import ./nix/tests/inference-payg.nix { inherit pkgs; };
        # Two of three keys move an escrowed payment: an edge, the buyer's
        # box and the seller's box on a local chain (nix/tests/market-escrow.nix).
        losos-market-escrow = import ./nix/tests/market-escrow.nix { inherit pkgs; };
        losos-installer-screen = import ./nix/tests/installer-screen.nix { inherit pkgs common; };
        losos-installer-report = import ./nix/tests/installer-report.nix { inherit pkgs common; };
        # LosOS Repos: the configuration repository's round trip through
        # lososd, clone and push through nginx, and who it believes.
        losos-repos = import ./nix/tests/repos.nix { inherit pkgs; };
        # Its pages in Chromium: code, a pull request merged, the worktrees.
        losos-repos-pages = import ./nix/tests/repos-pages.nix { inherit pkgs; };
        # LosOS Repos's issue tracker: issues carried over and LosOS Cloud's
        # boards taken in, closing words in commits and pull requests, and
        # the pages from Chromium (nix/tests/repos-issues.nix).
        losos-repos-issues = import ./nix/tests/repos-issues.nix { inherit pkgs; };
        # LosOS Wiki: spaces kept as LosOS Repos wikis, written with git and in
        # the browser, the directory with the knowledge bases, and each
        # space's published site (nix/tests/wiki.nix).
        losos-wiki = import ./nix/tests/wiki.nix { inherit pkgs; };
        # People of another box in LosOS Repos by their chat address, and a
        # repository's chat room between two boxes (nix/tests/repos-federation.nix).
        losos-repos-federation = import ./nix/tests/repos-federation.nix { inherit pkgs; };
        # Mesh CI: a push to LosOS Repos runs its GitHub Actions workflows on
        # two boxes through pm and Mesh CI's pm plugin, a service container
        # and a pm recipe included, statuses back on the commit.
        losos-mesh-ci = import ./nix/tests/mesh-ci.nix {
          inherit pkgs;
          pmSrc = pm;
        };
        # The same with the real admin UI on boxa and a laptop that takes
        # the pull request's pictures of the Mesh CI pages.
        losos-mesh-ci-screens = import ./nix/tests/mesh-ci.nix {
          inherit pkgs;
          pmSrc = pm;
          screens = true;
        };
        # LosOS Reviewer: the code model's reviews of pull requests, on
        # recorded answers (nix/tests/repos-reviewer.nix).
        losos-repos-reviewer = import ./nix/tests/repos-reviewer.nix { inherit pkgs; };
        # The signed installer medium under OVMF's Secure Boot build, with a
        # throwaway key: refused without that key, unsigned or tampered with
        # (nix/tests/secure-boot.nix). Builds the ISO, so it is slow.
        losos-secure-boot = import ./nix/tests/secure-boot.nix {
          inherit pkgs;
          iso = self.nixosConfigurations.iso;
          inherit (self.packages.${system}) losos-sign-iso;
        };
        # The installer ISO as a file on a Ventoy stick, under UEFI and BIOS.
        losos-ventoy = import ./nix/tests/ventoy.nix { inherit pkgs self; };
        # Two edgeless appliances over mDNS: share, then refuse a changed key.
        losos-edgeless-mesh = import ./nix/tests/edgeless-mesh.nix { inherit pkgs self; };
        # The appliance boots with no failed unit and switches to a changed one.
        losos-boot-units = import ./nix/tests/boot-units.nix { inherit pkgs self; };
        # Not a VM: the retired losos.proxy.* / losos.edge.* names still
        # evaluate as losos.edgeGateway.* (nix/tests/edge-gateway-rename.nix).
        losos-edge-gateway-rename = import ./nix/tests/edge-gateway-rename.nix {
          inherit pkgs;
          inherit (nixpkgs) lib;
          box =
            (self.nixosConfigurations.install.extendModules {
              modules = [
                {
                  # overrides.nix assigns the new name; the alias copies the
                  # old one at the same priority, so both must agree.
                  losos.edgeGateway.tunnel.enable = nixpkgs.lib.mkForce true;
                  losos.proxy.enable = true;
                  losos.proxy.registrarUrl = nixpkgs.lib.mkForce "http://gw.test:8443";
                  losos.proxy.edgeTunnelEndpoint = nixpkgs.lib.mkForce "gw.test:2333";
                  losos.proxy.hostname = nixpkgs.lib.mkForce "box.example.test";
                }
              ];
            }).config;
          edge =
            (self.nixosConfigurations.edge-gateway.extendModules {
              modules = [
                {
                  losos.edge.enable = nixpkgs.lib.mkForce true;
                  losos.edge.publicDomain = nixpkgs.lib.mkForce "acme.test";
                  losos.edge.bansFile = nixpkgs.lib.mkForce "/tmp/edge-bans.json";
                  losos.edge.gateway.enable = nixpkgs.lib.mkForce true;
                }
              ];
            }).config;
        };
        losos-edgeless-eval = import ./nix/tests/edgeless-eval.nix {
          inherit pkgs;
          inherit (nixpkgs) lib;
          edgeless = self.nixosConfigurations.install-edgeless.config;
          stock = self.nixosConfigurations.install.config;
          iso = self.nixosConfigurations.iso-edgeless.config;
          stockIso = self.nixosConfigurations.iso.config;
          edgeTang =
            (self.nixosConfigurations.install-edgeless.extendModules {
              modules = [
                {
                  losos.tpm.enable = nixpkgs.lib.mkForce true;
                  losos.tpm.tang = [
                    {
                      url = "https://register.example/tang/box";
                      thumbprint = "x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk";
                      edge = true;
                    }
                  ];
                }
              ];
            }).config;
        };
        losos-demo-edge-eval = import ./nix/demo/official-edge/eval.nix { inherit pkgs self; };
        losos-demo-edge = import ./nix/tests/demo-edge.nix { inherit pkgs; };
        # Not a VM: Super duper secure messaging mode (SimpleX beside Matrix,
        # Tor by default, sensitive-topic suggestions) on the install
        # configuration, plus tor.enable = false and suggestions on/off
        # variants; the stock install has no such service
        # (nix/tests/super-duper-secure-eval.nix).
        losos-super-duper-secure-eval = import ./nix/tests/super-duper-secure-eval.nix {
          inherit pkgs self;
          inherit (nixpkgs) lib;
        };
        # Not a VM: asserts on the evaluated install configuration, so
        # `nix flake check --no-build` turns red when a default drifts.
        losos-invariants = import ./nix/tests/invariants.nix {
          inherit pkgs self;
          inherit (nixpkgs) lib;
          inherit (self.nixosConfigurations.install) config;
          mesh =
            (self.nixosConfigurations.install.extendModules {
              modules = [
                {
                  losos.edgeGateway.tunnel.enable = nixpkgs.lib.mkForce true;
                  losos.hostName = nixpkgs.lib.mkForce "invariants";
                  losos.cluster.enable = nixpkgs.lib.mkForce true;
                }
              ];
            }).config;
        };
        # No baked-in edge host in the published defaults or the live-edge demo.
        losos-no-hardcoded-edge = import ./nix/tests/no-hardcoded-edge.nix {
          inherit pkgs;
          inherit (self.nixosConfigurations.install) config;
          src = ./.;
        };
      };
    };
}
