# nixos-test-vms for the edge as a way out (modules/edge-exit.nix,
# edge/registrar/src/exit.rs, handbook/docs/in-depth/edge-exit.md), and the
# WireGuard preshared key a computer may enrol with.
#
# Two VMs: `edge` (losos.edgeGateway with exit.enable, one tenant allowed
# out) and `desk`, a computer that enrols over the registrar's API and
# dials the exit with wireguard-tools. Asserted:
#   1. an enrolment with a preshared key is answered `preshared: true`, the
#      key lands in /var/lib/losos-exit/preshared/<id>, root's alone, never
#      in peers.json, and losos-exit-sync puts it on the peer;
#   2. the tunnel comes up with that key: desk reaches the edge's address;
#   3. with any other key on desk's side no handshake completes;
#   4. enrolling again without one takes the key off the peer, and the
#      tunnel without a key works; leaving drops the peer.
{ pkgs }:

let
  token = "/var/secrets/desk-token";
  tokenValue = "test-exit-token-0123456789abcdef";
  lososPkgs = import ../packages.nix { inherit pkgs; };
in
pkgs.testers.nixosTest {
  name = "losos-edge-exit";

  nodes = {
    edge = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
        ../../modules/edge-exit.nix
      ];
      _module.args.self = {
        packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;
      };
      systemd.tmpfiles.rules = [
        "d /var/secrets 0700 root root - -"
        "f ${token} 0600 root root - ${tokenValue}"
      ];
      losos.edgeGateway = {
        enable = true;
        acmeEmail = "test@losos.cfd";
        # desk calls the API over the test network, as edge-vm.nix does.
        registrarApiBind = "::";
        registrarApiPort = 8443;
        tunnelBindPort = 2333;
        tunnelPortRange = "50000-50010";
        exit = {
          enable = true;
          subnet = "10.153.0.0/24";
          endpoint = "edge:51820";
        };
        tenants.desk = {
          hostname = "desk.losos.cfd";
          tokenFile = token;
          exit = true;
        };
      };
      networking.firewall.allowedTCPPorts = [ 8443 ];
      environment.systemPackages = [
        pkgs.jq
        pkgs.wireguard-tools
      ];
    };

    desk = _: {
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
        pkgs.wireguard-tools
      ];
    };
  };

  testScript = ''
    import json

    def enrol(psk):
        body = {"appliance_id": "desk", "token": "${tokenValue}",
                "public_key": desk.succeed("cat /root/pub").strip()}
        if psk:
            body["preshared_key"] = desk.succeed("cat /root/psk").strip()
        desk.succeed(f"echo '{json.dumps(body)}' > /root/enrol.json")
        out = desk.succeed(
            "curl -fsS -H 'Content-Type: application/json' "
            "--data @/root/enrol.json http://edge:8443/exit"
        )
        return json.loads(out)

    def tunnel(answer, psk_file):
        # A fresh interface each time, so no handshake of an earlier try
        # carries over.
        desk.succeed("ip link del wg0 2>/dev/null || true")
        desk.succeed(
            "ip link add wg0 type wireguard && "
            f"ip addr add {answer['address']} dev wg0 && "
            "wg set wg0 private-key /root/priv "
            f"peer {answer['server_public_key']} preshared-key {psk_file} "
            f"endpoint {answer['endpoint']} allowed-ips 10.153.0.1/32 && "
            "ip link set wg0 up && ip route add 10.153.0.1/32 dev wg0"
        )

    def peer_psk():
        return edge.succeed("wg show losos-exit preshared-keys").split()

    start_all()
    edge.wait_for_unit("losos-registrar.service")
    edge.wait_for_unit("wireguard-losos-exit.service")
    edge.wait_until_succeeds("curl -fsS http://127.0.0.1:8443/health", timeout=300)
    desk.wait_for_unit("multi-user.target")
    desk.succeed("umask 077; wg genkey > /root/priv; wg pubkey < /root/priv > /root/pub")
    desk.succeed("umask 077; wg genpsk > /root/psk; wg genpsk > /root/other")

    with subtest("an enrolment with a preshared key puts it on the peer, root's alone"):
        answer = enrol(True)
        assert answer["preshared"] is True, answer
        psk = desk.succeed("cat /root/psk").strip()
        stat = edge.succeed("stat -c '%a %U' /var/lib/losos-exit/preshared/desk").strip()
        assert stat == "600 root", stat
        stat = edge.succeed("stat -c '%a %U' /var/lib/losos-exit/preshared").strip()
        assert stat == "700 root", stat
        edge.fail(f"grep -F '{psk}' /var/lib/losos-exit/peers.json")
        edge.wait_until_succeeds(f"wg show losos-exit preshared-keys | grep -F '{psk}'", timeout=60)

    with subtest("the tunnel comes up with that key"):
        tunnel(answer, "/root/psk")
        desk.wait_until_succeeds("ping -c1 -W2 10.153.0.1", timeout=60)

    with subtest("with any other key no handshake completes"):
        tunnel(answer, "/root/other")
        desk.fail("ping -c3 -W3 10.153.0.1")
        hs = desk.succeed("wg show wg0 latest-handshakes").split()
        assert hs[-1] == "0", hs

    with subtest("enrolling again without one takes it off, and leaving drops the peer"):
        answer = enrol(False)
        assert answer["preshared"] is False, answer
        edge.fail("test -e /var/lib/losos-exit/preshared/desk")
        edge.wait_until_succeeds("wg show losos-exit preshared-keys | grep -F '(none)'", timeout=60)
        tunnel(answer, "/dev/null")
        desk.wait_until_succeeds("ping -c1 -W2 10.153.0.1", timeout=60)
        desk.succeed(
            "curl -fsS -H 'Content-Type: application/json' "
            "--data '{\"appliance_id\":\"desk\",\"token\":\"${tokenValue}\"}' "
            "http://edge:8443/exit/leave"
        )
        edge.wait_until_succeeds("test -z \"$(wg show losos-exit peers)\"", timeout=60)
  '';
}
