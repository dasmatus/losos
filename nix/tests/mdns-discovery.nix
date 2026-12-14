# A box with nothing configured finds an edge over mDNS.
#
# Boots two VMs on one virtual network:
#   * `edge` — losos.edgeGateway.enable with lan.advertise, so it publishes
#              `_losos-edge._tcp` with a `url=` record (modules/edge.nix).
#   * `box`  — lososd and the box's mDNS (modules/mdns.nix). It does not set
#              losos.edgeGateway.registrarUrl or tunnelEndpoint: those stay at
#              the published null default.
#
# Asserts:
#   1. the advert is on the wire;
#   2. lososd's scan finds that edge and no other, source lan;
#   3. configuredUrl is null and lososd has no LOSOS_EDGE_URL, so the box
#      did not probe a baked-in host;
#   4. the chosen path is the LAN edge;
#   5. the edge goes away and the next scan says none; it comes back and
#      the box finds it again with still nothing configured.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  proxyToken = "/var/secrets/losos-proxy-token";
in

pkgs.testers.nixosTest {
  name = "losos-mdns-discovery";

  nodes = {
    edge =
      { ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/edge.nix
        ];
        _module.args.self = {
          packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;
        };
        networking.hostName = "edge";
        losos.edgeGateway = {
          enable = true;
          acmeEmail = "test@losos.cfd";
          registrarApiPort = 8443;
          tunnelPortRange = "50000-50010";
          reconcileInterval = "2s";
          tenants.mattbox = {
            hostname = "mattbox.losos.cfd";
            tokenFile = proxyToken;
          };
          lan.advertise = true;
        };
        systemd.tmpfiles.rules = [
          "d /var/secrets 0700 root root - -"
          "f ${proxyToken} 0600 root root - test-proxy-token-0123456789abcdef"
        ];
        virtualisation = {
          memorySize = 1024;
          cores = 2;
        };
      };

    box =
      { pkgs, config, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/daemon.nix
          ../../modules/mdns.nix
        ];
        networking.hostName = "mattbox";
        losos.backend.package = lososPkgs.losos-ctl;
        losos.mdns.enable = true;
        # The point of the test: no registrarUrl, no tunnel endpoint.
        assertions = [
          {
            assertion = config.losos.edgeGateway.registrarUrl == null;
            message = "mdns-discovery box must not set losos.edgeGateway.registrarUrl";
          }
          {
            assertion = config.losos.edgeGateway.tunnelEndpoint == null;
            message = "mdns-discovery box must not set losos.edgeGateway.tunnelEndpoint";
          }
        ];
        environment.systemPackages = [
          pkgs.jq
          pkgs.procps
        ];
        virtualisation = {
          memorySize = 1024;
          cores = 2;
        };
      };
  };

  testScript = ''
    import json
    import shlex

    edge.start()
    box.start()

    edge.wait_for_unit("losos-registrar.service")
    edge.wait_for_unit("systemd-resolved.service")
    edge.wait_until_succeeds("curl -fsS http://localhost:8443/health")

    box.wait_for_unit("systemd-resolved.service")
    box.wait_until_succeeds("losos-ctl state --json")
    box.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
    token = box.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()
    hdr = f"Authorization: Bearer {token}"

    def api(method, path):
        cmd = (
            f"curl -s -o /tmp/body -w '%{{http_code}}' -X {method} -H '{hdr}' "
            f"127.0.0.1:8082{path}"
        )
        code = box.succeed(cmd).strip()
        body = box.succeed("cat /tmp/body")
        return code, body

    browse = box.wait_until_succeeds(
      "resolvectl service 'losos edge on edge' _losos-edge._tcp local"
    )
    print("browse:", browse)
    assert "url=http://edge.local:8443" in browse, f"advert without the url record: {browse!r}"

    def edge_doc():
        code, body = api("GET", "/api/edge")
        assert code == "200", f"/api/edge answered {code}: {body!r}"
        return json.loads(body)

    def wait_edge(reachable):
        def probe(_):
            return edge_doc()["reachable"] == reachable
        with box.nested(f"waiting for /api/edge reachable={reachable}"):
            retry(probe, timeout_seconds=90)

    wait_edge(True)
    doc = edge_doc()
    print("edge:", doc)
    assert doc["lanSearched"] is True, doc
    assert doc["configuredUrl"] is None, doc
    assert [e["url"] for e in doc["edges"]] == ["http://edge.local:8443"], doc
    assert doc["edges"][0]["source"] == "lan", doc
    assert doc["edges"][0]["name"].startswith("losos edge on"), doc
    assert doc["path"]["url"] == "http://edge.local:8443", doc
    assert doc["path"]["source"] == "lan", doc
    facade = json.loads(box.succeed("losos-ctl edge --json"))
    assert facade["reachable"] is True, facade
    assert facade.get("configuredUrl") in (None, ""), facade

    env = box.succeed("tr '\\0' '\\n' < /proc/$(pgrep -n lososd)/environ")
    assert "LOSOS_EDGE_URL=" not in env, env
    assert "register.dasmat.us" not in env, env

    edge.succeed("systemctl stop losos-registrar.service")
    wait_edge(False)
    doc = edge_doc()
    assert doc["edges"] == [], doc
    assert doc["lanSearched"] is True, doc
    assert doc["configuredUrl"] is None, doc
    assert doc.get("path") in (None, {}), doc

    edge.succeed("systemctl start losos-registrar.service")
    edge.wait_until_succeeds("curl -fsS http://localhost:8443/health")
    wait_edge(True)
    doc = edge_doc()
    assert doc["edges"][0]["source"] == "lan", doc
    assert doc["configuredUrl"] is None, doc
    assert doc["path"]["source"] == "lan", doc
  '';
}
