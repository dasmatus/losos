# The SimpleX relay (SMP server) of nix/tests/super-duper-secure.nix: the
# upstream simplexmq release binary, run on the test's own network, with a
# throwaway identity made for this test alone. `fingerprint` is the hash of
# that CA certificate, which is how a SimpleX client names the relay.
{ pkgs, lib, ... }:

let
  version = "7.1.0";
  smpServer = pkgs.stdenv.mkDerivation {
    pname = "smp-server";
    inherit version;
    src = pkgs.fetchurl {
      url = "https://github.com/simplex-chat/simplexmq/releases/download/v${version}/smp-server-ubuntu-24_04-x86-64";
      hash = "sha256-oSGhOeels2yRMum3T6BzDrI7FmHoEQZttaJs1+bjBjs=";
    };
    dontUnpack = true;
    nativeBuildInputs = [ pkgs.autoPatchelfHook ];
    buildInputs = [
      pkgs.zlib
      pkgs.openssl
      pkgs.gmp
    ];
    installPhase = "install -Dm755 $src $out/bin/smp-server";
    meta.mainProgram = "smp-server";
  };

  ini = pkgs.writeText "smp-server.ini" (
    lib.generators.toINI { } {
      INFORMATION.hosting_type = "virtual";
      STORE_LOG = {
        enable = "on";
        store_queues = "memory";
        store_messages = "memory";
        restore_messages = "on";
        expire_messages_days = 21;
      };
      AUTH.new_queues = "on";
      TRANSPORT = {
        host = "relay";
        port = 5223;
        websockets = "off";
      };
      WEB.static_path = "/var/opt/simplex/www";
    }
  );
in
{
  fingerprint = "2cx6gHGsnDVoBvdCUQ-VhKr2aCiYhVEPEyX6zmphEU4=";

  node = {
    environment.etc = {
      "opt/simplex/smp-server.ini".source = ini;
      "opt/simplex/fingerprint".text = "2cx6gHGsnDVoBvdCUQ-VhKr2aCiYhVEPEyX6zmphEU4=\n";
      "opt/simplex/ca.crt".text = ''
        -----BEGIN CERTIFICATE-----
        MIIBazCCAR2gAwIBAgIUOSb28qK5L4IZru/9Ja9EVxP0HbQwBQYDK2VwMCoxFjAU
        BgNVBAMMDVNNUCBzZXJ2ZXIgQ0ExEDAOBgNVBAoMB1NpbXBsZVgwIBcNMjYxMjE0
        MDc1NjAwWhgPNDc2NDExMDkwNzU2MDBaMCoxFjAUBgNVBAMMDVNNUCBzZXJ2ZXIg
        Q0ExEDAOBgNVBAoMB1NpbXBsZVgwKjAFBgMrZXADIQB6hEyu2JXNEJdTitXdj6Zi
        XhmdZ9LS43WfmtHXgwVjTaNTMFEwHQYDVR0OBBYEFIsVqd3PNkCtDFvh501c86i0
        8e5FMB8GA1UdIwQYMBaAFIsVqd3PNkCtDFvh501c86i08e5FMA8GA1UdEwEB/wQF
        MAMBAf8wBQYDK2VwA0EAk+rqfeOnxJQbYDV4xWRVczLAPR7SiQds7nwrMiQD7nWj
        tmY7Ra6aUTn36AzfkmaFNfU9JA68eXxp8XADJBAEAw==
        -----END CERTIFICATE-----
      '';
      "opt/simplex/server.crt".text = ''
        -----BEGIN CERTIFICATE-----
        MIIBbTCCAR+gAwIBAgIUejig5KOPnT1JDY+SAOW5R6e16pQwBQYDK2VwMCoxFjAU
        BgNVBAMMDVNNUCBzZXJ2ZXIgQ0ExEDAOBgNVBAoMB1NpbXBsZVgwIBcNMjYxMjE0
        MDc1NjAwWhgPNDc2NDExMDkwNzU2MDBaMBAxDjAMBgNVBAMMBXJlbGF5MCowBQYD
        K2VwAyEAD3sgqWz/sOchFhSL7n5nJ1Z+oQW6BNWNp2yMCB6h3WKjbzBtMAkGA1Ud
        EwQCMAAwCwYDVR0PBAQDAgPIMBMGA1UdJQQMMAoGCCsGAQUFBwMBMB0GA1UdDgQW
        BBTKS37TJ5tK5wpOR2TUpOH/0TonazAfBgNVHSMEGDAWgBSLFandzzZArQxb4edN
        XPOotPHuRTAFBgMrZXADQQDgY71Gqp2fwv57fDAzvh9Z0abWypV8eK2lQKbj1B1C
        ggISb30keuQU891B4TqmJzesQ1MIN4+vA6XxMsG5mEoA
        -----END CERTIFICATE-----
      '';
      "opt/simplex/server.key".text = ''
        -----BEGIN PRIVATE KEY-----
        MC4CAQAwBQYDK2VwBCIEIF/AGVxLWcJJl0IDe7b5cEvpRdrusgYhx1Hk4uAXfNSq
        -----END PRIVATE KEY-----
      '';
    };
    systemd.services.smp-server = {
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];
      serviceConfig.ExecStart = "${lib.getExe smpServer} start";
    };
    systemd.tmpfiles.rules = [ "d /var/opt/simplex 0700 root root -" ];
    networking.firewall.allowedTCPPorts = [ 5223 ];
    virtualisation.vlans = [ 1 ];
  };
}
