# The demo's edge, booted: what iso-demo and the two bootstrap.ts scripts
# rely on, with a registrar in a VM in place of the one on Render.
#
#   * `edge`   a registrar that does not advertise itself, so nothing finds
#              it over mDNS;
#   * `named`  a box whose QEMU has the scripts' own -smbios argument;
#   * `wrong`  the same with a value that is not an address;
#   * `stock`  the same box with no argument.
#
# Asserts that lososd on `named` finds the edge as its configured one, that
# the other two find none and probe none, and that the installer writes a
# medium's edge into install-target.nix and refuses a bad one.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  proxyToken = "/var/secrets/losos-proxy-token";
  box =
    host:
    { lib, pkgs, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/daemon.nix
        ../../modules/mdns.nix
        ../../modules/edge-from-host.nix
      ];
      losos.backend.package = lososPkgs.losos-ctl;
      losos.mdns.enable = true;
      # The installed box's stage 1, where systemd first reads credentials.
      boot.initrd.systemd.enable = true;
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
        emptyDiskImages = [ 2048 ];
        qemu.options = lib.optional (
          host != null
        ) "-smbios type=11,value=io.systemd.credential:losos.edge-url=${host}";
      };
    };
in

pkgs.testers.nixosTest {
  name = "losos-demo-edge";

  nodes = {
    edge = {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
      ];
      _module.args.self.packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;
      losos.edgeGateway = {
        enable = true;
        acmeEmail = "test@losos.cfd";
        registrarApiPort = 8443;
        registrarApiBind = "0.0.0.0";
        tunnelPortRange = "50000-50010";
        tenants.mattbox = {
          hostname = "mattbox.losos.cfd";
          tokenFile = proxyToken;
        };
      };
      networking.firewall.allowedTCPPorts = [ 8443 ];
      systemd.tmpfiles.rules = [
        "d /var/secrets 0700 root root - -"
        "f ${proxyToken} 0600 root root - test-proxy-token-0123456789abcdef"
      ];
      virtualisation.memorySize = 1024;
    };
    named = box "http://edge:8443";
    wrong = box "edge:8443";
    stock = box null;
  };

  testScript = ''
    import json

    edge.start()
    edge.wait_for_unit("losos-registrar.service")
    edge.wait_until_succeeds("curl -fsS http://localhost:8443/health")

    def boot(box):
        box.start()
        box.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")

    def scan(box):
        doc = json.loads(box.wait_until_succeeds(
            "losos-ctl edge --json | jq -e 'select(.lanSearched)'"
        ))
        print("edge:", doc)
        return doc

    with subtest("the host's edge is the box's configured one"):
        boot(named)
        named.wait_until_succeeds("losos-ctl edge --json | jq -e .reachable")
        doc = scan(named)
        assert doc["configuredUrl"] == "http://edge:8443", doc
        assert [(e["url"], e["source"]) for e in doc["edges"]] == [
            ("http://edge:8443", "configured")
        ], doc

    with subtest("the installer writes the medium's edge"):
        install = (
            "systemd-run --wait --pipe -E PATH=\"$PATH\" -p SetCredential=losos.edge-url:{} "
            "losos-ctl install --emit-target /tmp/target.nix --drives /dev/vdb --bios --no-tpm"
        )
        named.succeed(install.format("https://edge.test"))
        named.succeed(
            "grep -F 'registrarUrl = lib.mkDefault \"https://edge.test\";' /tmp/target.nix",
            "grep -Fx '{ lib, ... }:' /tmp/target.nix",
            "rm /tmp/target.nix",
        )
        named.fail(install.format("edge.test"))
        named.fail("test -e /tmp/target.nix")
    named.shutdown()

    with subtest("a value that is not an address names no edge"):
        boot(wrong)
        wrong.succeed("systemctl is-failed losos-edge-from-host.service")
        doc = scan(wrong)
        assert doc["configuredUrl"] is None and doc["edges"] == [], doc
    wrong.shutdown()

    with subtest("a box whose host names none skips the unit"):
        boot(stock)
        stock.succeed(
            "test \"$(systemctl show -P ConditionResult losos-edge-from-host.service)\" = no"
        )
        doc = scan(stock)
        assert doc["configuredUrl"] is None and doc["edges"] == [], doc
  '';
}
