# The market's production wiring, which the Rust suite cannot reach.
#
# edge/registrar's tests start the registrar as a task with plaintext fixture
# files. What ships is a systemd unit that decrypts sealed blobs with
# LoadCredentialEncrypted= and falls back to the word `unsealed` when one is
# missing. None of that is in the Rust code, so this file boots one edge with
# a USDC market on and asserts each piece:
#
#   1. the blobs on disk are ciphertext, and the plaintext exists only in the
#      registrar's credential tmpfs, not on its command line;
#   2. the market runs on USDC alone: no card gate unit, no card routes, and
#      the hardware catalogue is priced in dollars;
#   3. the slot length and held-rails-only reach the registrar's command
#      line;
#   4. with a blob missing, the registrar still starts and serves.
#
# The market requires the mesh (`losos.edgeGateway.market.enable -> cluster.enable`),
# because paid storage is fulfilled there. The mesh itself is not what this
# file is about, and rke2's control plane cannot start in a VM without its
# airgap images, so rke2 and the RBAC extractor are switched off here. No
# chain is reached: the RPC URL points at a closed port, and nothing in this
# file asks the registrar to read the chain.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  # Fixture values, sealed at boot. The RPC URL stands for a provider URL
  # with a key in it; the releaser key is anvil's second default key.
  rpcUrl = "http://127.0.0.1:9/vm-provider-key-0123456789";
  releaserKey = "59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d";

  rpcSealed = "/var/secrets/losos-usdc-rpc-base-sepolia.cred";
  releaserSealed = "/var/secrets/losos-usdc-releaser-key.cred";
  agentToken = "/var/secrets/losos-mesh-agent-token";
in

pkgs.testers.nixosTest {
  name = "losos-edge-market";

  nodes.edge =
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
      ];

      _module.args.self = {
        packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;
      };

      losos.edgeGateway = {
        enable = true;
        acmeEmail = "test@losos.cfd";
        cluster = {
          enable = true;
          advertiseAddr = "192.0.2.1";
          agentTokenFile = agentToken;
        };
        market = {
          enable = true;
          hardware.enable = true;
          offlineRefundAfter = 7200;
          usdc = {
            enable = true;
            networks.base-sepolia = {
              pay = "0x5fbdb2315678afecb367f032d93f642f64180aa3";
              treasury = "0x9965507d1a55bcc2695c58ba16fb37d819b0a4dc";
              rpcUrlSealed = rpcSealed;
            };
            releaserKeySealed = releaserSealed;
          };
        };
      };

      # See the header: the mesh is required by the market but not exercised.
      services.rke2.enable = lib.mkForce false;
      systemd.services.losos-mesh-rbac.enable = false;

      systemd.tmpfiles.rules = [
        "d /var/secrets 0700 root root - -"
        "f ${agentToken} 0600 root root - test-agent-token"
      ];

      # How an operator provisions the secrets, done at boot: sealed from
      # stdin under the names the registrar's LoadCredentialEncrypted=
      # expects, so no plaintext file ever exists. There is no TPM in the
      # VM, so systemd-creds seals with the host key, which is the no-TPM
      # edge's real path too.
      systemd.services.seal-usdc-fixtures = {
        wantedBy = [ "multi-user.target" ];
        before = [ "losos-registrar.service" ];
        requiredBy = [ "losos-registrar.service" ];
        after = [ "systemd-tmpfiles-setup.service" ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
        script = ''
          printf '%s' '${rpcUrl}' \
            | systemd-creds encrypt --name=usdc-rpc-base-sepolia - ${rpcSealed}
          printf '%s' '${releaserKey}' \
            | systemd-creds encrypt --name=usdc-releaser-key - ${releaserSealed}
        '';
      };

      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };

  testScript = ''
    import json

    API = "http://127.0.0.1:8443"
    REGISTRAR = "losos-registrar.service"

    def status(method, path):
        return edge.succeed(
            f"curl -s -o /dev/null -w '%{{http_code}}' -X {method} "
            f"-H 'Content-Type: application/json' -d '{{}}' {API}{path}"
        ).strip()

    edge.start()
    edge.wait_for_unit("seal-usdc-fixtures.service")
    edge.wait_for_unit(REGISTRAR)
    edge.wait_for_open_port(8443)

    with subtest("the secrets are ciphertext on disk and plaintext only in the registrar's tmpfs"):
        edge.fail("grep -rqF '${rpcUrl}' /var/secrets")
        edge.fail("grep -rqF '${releaserKey}' /var/secrets")
        creds = f"/run/credentials/{REGISTRAR}"
        assert edge.succeed(f"cat {creds}/usdc-rpc-base-sepolia") == "${rpcUrl}"
        assert edge.succeed(f"cat {creds}/usdc-releaser-key") == "${releaserKey}"
        cmd = edge.succeed(f"systemctl show -p ExecStart --value {REGISTRAR}")
        assert "vm-provider-key" not in cmd and "${releaserKey}" not in cmd, cmd
        assert "--market-usdc network=base-sepolia" in cmd, cmd

    with subtest("the market takes USDC only: no card gate, no card routes"):
        edge.fail("systemctl cat losos-stripe-gate.service")
        edge.fail("test -e /run/losos-stripe-gate")
        for path in ["/market/webhook", "/market/seller/onboard"]:
            code = status("POST", path)
            assert code == "404", f"{path} answered {code}"
        listings = json.loads(edge.succeed(f"curl -sf {API}/market/listings"))
        assert listings == [], listings

    with subtest("the hardware catalogue is priced in dollars"):
        catalogue = json.loads(edge.succeed(f"curl -sf {API}/market/hardware"))
        assert [i["sku"] for i in catalogue["items"]] == ["box", "gateway"], catalogue
        assert catalogue["currency"] == "usd", catalogue

    with subtest("the slot rules reach the registrar, and only held rails are offered"):
        assert "--market-offline-refund-after 7200" in cmd, cmd
        assert "--market-direct-pay" not in cmd, cmd

    with subtest("without a blob the registrar still starts and serves"):
        edge.succeed(f"systemctl stop {REGISTRAR}")
        edge.succeed("mv ${rpcSealed} /root/rpc.cred.away")
        edge.succeed(f"systemctl start {REGISTRAR}")
        edge.wait_for_unit(REGISTRAR)
        edge.wait_for_open_port(8443)
        creds = f"/run/credentials/{REGISTRAR}"
        assert edge.succeed(f"cat {creds}/usdc-rpc-base-sepolia") == "unsealed"
        edge.succeed(f"curl -sf {API}/health")
        edge.succeed(f"curl -sf {API}/market/hardware")
  '';
}
