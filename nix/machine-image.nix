# The image a rented virtual machine runs in: QEMU, and `losos-machine`
# (backend/machine) as its only process. The edge makes one Swarm service
# of it per machine (edge/registrar/src/machines/), and the box that hosts
# the machine runs it on its mesh daemon.
#
# The tag is the contract between the two (the LOSOS_MACHINE spec, the
# paths and the ports), not the output hash: the edge names the image and a
# box on another build answers with its own. Raise it in this file and in
# the edge's `Machine::image` when that contract changes. No registry holds the
# image; each hosting box loads it from its store
# (modules/docker/machines.nix).
{
  pkgs,
  buildRustPackage,
  rustWorkspace,
}:
let
  # QEMU for one kind of guest and nothing else: no display, no sound, no
  # USB, no other processor. Its own seccomp filter stays in.
  qemu =
    (pkgs.qemu.override {
      minimal = true;
      hostCpuTargets = [ "x86_64-softmmu" ];
      seccompSupport = true;
      enableTools = true;
      enableBlobs = true;
      enableDocs = false;
      pluginsSupport = false;
    }).overrideAttrs
      (old: {
        # The guest's network, which the minimal build leaves out.
        buildInputs = old.buildInputs ++ [ pkgs.libslirp ];
        # The firmware of processors this build cannot run.
        postInstall = (old.postInstall or "") + ''
          cd $out/share/qemu
          rm -f edk2-* skiboot* slof* opensbi* s390-* hppa-* palcode* openbios* u-boot* npcm* *.dtb
          cd -
        '';
      });

  # UEFI for the images that boot no other way.
  firmware = pkgs.runCommand "losos-machine-firmware" { } ''
    mkdir -p $out/share/firmware
    cp ${pkgs.OVMF.fd}/FV/OVMF_CODE.fd ${pkgs.OVMF.fd}/FV/OVMF_VARS.fd $out/share/firmware/
  '';
in
rec {
  losos-machine = buildRustPackage {
    pname = "losos-machine";
    version = "0.1.0";
    inherit (rustWorkspace) src cargoDeps;
    buildAndTestSubdir = "backend/machine";
    doCheck = false;
    meta.mainProgram = "losos-machine";
  };

  losos-image-machine = pkgs.dockerTools.buildLayeredImage {
    name = "losos.local/machine";
    tag = "1";
    compressor = "zstd";
    contents = [
      losos-machine
      qemu
      firmware
      pkgs.cacert
      pkgs.curl
      pkgs.dosfstools
      pkgs.gnutar
      pkgs.gzip
      pkgs.mtools
      pkgs.skopeo
      pkgs.xz
      pkgs.zstd
    ];
    # The guest's user (`User::Guest`), so the tools find a name for it.
    fakeRootCommands = ''
      mkdir -p etc disk run tmp
      chmod 1777 tmp
      echo 'root:x:0:0:root:/:/bin/false' > etc/passwd
      echo 'machine:x:8006:8006:machine:/:/bin/false' >> etc/passwd
      echo 'root:x:0:' > etc/group
      echo 'machine:x:8006:' >> etc/group
    '';
    config = {
      Entrypoint = [ "/bin/losos-machine" ];
      Env = [
        "PATH=/bin"
        "SSL_CERT_FILE=/etc/ssl/certs/ca-bundle.crt"
      ];
      Volumes."/disk" = { };
    };
  };
}
