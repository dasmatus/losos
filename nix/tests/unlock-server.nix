# nixos-test-vms for losos.tpm.unlockServer: a box installed with the TPM2
# alone is given a Tang server afterwards, and has it taken away again.
#
# The seam and the router of nix/tests/network-unlock.nix, with one boot entry
# for each side of the setting. Asserted:
#   1. a server that does not answer with the key named seals nothing,
#   2. sealing makes the recovery code a passphrase, and leaves the TPM2's own
#      key slot alone,
#   3. the first boot through the server takes that slot away,
#   4. without the setting, the box first asks for the recovery code, then
#      gives the TPM2 its slot back, takes the code away and boots unattended.
{
  pkgs,
  common,
}:

let
  tangPort = 7500;
  tangUrl = "http://192.168.1.2:${toString tangPort}";
  # One boot entry, with production's initrd as in network-unlock.nix.
  entry =
    unlockServer:
    { config, lib, ... }:
    let
      generated = config.disko.devices._config;
      persistFs = map (c: c."/persist") (
        builtins.filter (c: c ? "/persist") generated.fileSystems.contents
      );
    in
    {
      losos.tpm = { inherit unlockServer; };
      virtualisation.fileSystems."/persist" = lib.mkMerge (persistFs ++ [ { neededForBoot = true; } ]);
      boot.initrd.luks.devices = lib.mkMerge (
        map (
          c: lib.mkVMOverride (lib.attrByPath [ "initrd" "luks" "devices" ] { } c)
        ) generated.boot.contents
      );
    };
in
pkgs.testers.nixosTest {
  name = "losos-unlock-server";

  nodes.router = {
    services.tang = {
      enable = true;
      listenStream = [ (toString tangPort) ];
      ipAddressAllow = [
        "127.0.0.1/32"
        "192.168.1.0/24"
      ];
    };
    services.dnsmasq = {
      enable = true;
      settings = {
        interface = "eth1";
        bind-interfaces = true;
        port = 0;
        dhcp-range = [ "192.168.1.100,192.168.1.200,255.255.255.0,1h" ];
      };
    };
    networking.firewall.allowedTCPPorts = [ tangPort ];
    networking.firewall.allowedUDPPorts = [ 67 ];
    environment.systemPackages = [ pkgs.tang ];
  };

  nodes.machine =
    {
      config,
      lib,
      pkgs,
      ...
    }:
    {
      imports = [
        (import ./virtiofs.nix pkgs)
        ./grub-unlock-entry.nix
        common.nixosModules.disko
        ../../modules/options.nix
        ../../modules/disko.nix
        ../../modules/boot.nix
        ../../modules/network-unlock.nix
        ../../modules/installer.nix
      ];

      losos.installer.package = (import ../packages.nix { inherit pkgs; }).losos-ctl;
      losos.targetDrives = [ "/dev/vdb" ];
      disko.enableConfig = false;

      # GRUB lists the default system (0), then these by name: 1 and 2. The
      # thumbprint only has the right shape; the sealed key holds the real one.
      specialisation.chip.configuration = entry null;
      specialisation.server.configuration = entry "${tangUrl}#known-only-at-run-time-0000";

      boot.loader.efi.canTouchEfiVariables = lib.mkForce false;
      system.switch.enable = true;
      environment.etc."losos/disko-script".source = config.system.build.diskoScript;
      services.lvm.enable = true;
      environment.systemPackages = [
        pkgs.lvm2
        pkgs.cryptsetup
        pkgs.clevis
        (import ../../modules/disk-key.nix { inherit pkgs; })
      ];

      virtualisation = {
        memorySize = 2048;
        cores = 2;
        useBootLoader = true;
        useEFIBoot = true;
        tpm.enable = true;
        emptyDiskImages = [ 4096 ];
      };
    };

  testScript = ''
    import json

    code = "6f1c2a8e-4b3d-4f0a-9c1e-2d7b5a9e8f10"
    device = "/dev/persist-vg/persist"


    def status():
        return json.loads(machine.succeed("losos-disk-key status"))


    def opens(key):
        command = "cryptsetup open --test-passphrase --disable-external-tokens --key-file=-"
        return machine.execute(f"printf '%s' {key} | {command} {device}")[0] == 0


    def boot(number):
        machine.succeed(f"${pkgs.grub2}/bin/grub-editenv /boot/grub/grubenv set saved_entry={number}")
        machine.succeed("sync")
        machine.crash()
        machine.start()


    def unattended():
        machine.wait_for_unit("multi-user.target")
        log = machine.succeed("journalctl -b -u systemd-cryptsetup@persist.service")
        assert "Please enter" not in log, log


    router.start()
    router.wait_for_unit("dnsmasq.service")
    router.wait_for_unit("tangd.socket")
    thumbprint = router.wait_until_succeeds("tang-show-keys ${toString tangPort}").strip()

    machine.start()
    machine.wait_for_unit("multi-user.target")
    base = machine.succeed("readlink -f /run/current-system").strip()

    with subtest("installed with the TPM2 alone, the box opens its disk by itself"):
        machine.succeed("losos-install --disko-script /etc/losos/disko-script < /dev/null")
        machine.succeed("sync", "umount -R /mnt", "cryptsetup close persist")
        boot(1)
        unattended()
        assert status() == {"chip": True, "booted": False}, status()

    with subtest("without a recovery code or the right server nothing is sealed"):
        wrong = "x" * 43
        assert machine.execute(f"losos-disk-key seal ${tangUrl} {wrong}")[0] == 3
        assert machine.execute(f"losos-disk-key seal ${tangUrl} {thumbprint}")[0] == 4
        machine.fail("test -e /etc/keys/persist.jwe")

    with subtest("sealing adds the recovery code and leaves the chip's slot"):
        machine.succeed(f"install -d -m 700 /var/secrets; printf '%s' {code} > /var/secrets/losos-recovery-code")
        machine.succeed(f"losos-disk-key seal ${tangUrl} {thumbprint}")
        machine.succeed("clevis decrypt < /etc/keys/persist.jwe | cmp - /etc/keys/persist-keyfile")
        assert opens(code)
        assert not opens("not-the-code"), "the chip answered for a wrong passphrase"
        assert status() == {"chip": True, "booted": False}, status()

    with subtest("the first boot through the server takes the chip's slot away"):
        machine.succeed(f"{base}/bin/switch-to-configuration boot")
        boot(2)
        unattended()
        machine.wait_for_unit("losos-forget-chip.service")
        assert status() == {"chip": False, "booted": True}, status()
        assert opens(code)

    with subtest("without the setting the chip gets its slot back"):
        boot(1)
        machine.wait_for_console_text("Please enter")
        machine.send_console(f"{code}\n")
        machine.wait_for_unit("multi-user.target")
        machine.wait_for_unit("losos-chip-key.service")
        assert status() == {"chip": True, "booted": False}, status()
        assert not opens(code), "the recovery code still opens the disk"
        router.shutdown()
        boot(1)
        unattended()
  '';
}
