# The box sets its clock over NTS and from nothing else
# (modules/hardening/time.nix).
#
# `servers` answers for every time server the module names, one address each,
# with a certificate from a CA the boxes trust. `box` starts years in the
# past, before that certificate is valid, as with a flat clock battery.
# `fooled` gets the same names from a server with no NTS, as on a network
# that answers NTP itself, and must keep its own clock.
{ pkgs }:

let
  inherit (pkgs) lib;

  names = [
    "time.cloudflare.com"
    "ntppool1.time.nl"
    "nts.netnod.se"
    "ptbtime1.ptb.de"
    "time.dfm.dk"
  ];
  address = net: index: "192.168.1.${toString (net + index)}";
  hosts = net: lib.listToAttrs (lib.imap0 (index: name: lib.nameValuePair (address net index) [ name ]) names);

  certificates = pkgs.runCommand "time-test-certificates" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir $out && cd $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=time test CA" \
      -keyout ca.key -out ca.pem
    openssl req -newkey rsa:2048 -nodes -subj "/CN=time" -keyout time.key -out time.csr
    echo "subjectAltName=${lib.concatMapStringsSep "," (name: "DNS:${name}") names}" > san
    openssl x509 -req -in time.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 3650 \
      -extfile san -out time.pem
  '';

  server = net: extra: {
    networking.firewall.enable = false;
    networking.interfaces.eth1.ipv4.addresses = lib.imap0 (index: _: {
      address = address net index;
      prefixLength = 24;
    }) names;
    services.chrony = {
      enable = true;
      servers = [ ];
      extraConfig = ''
        local stratum 2
        allow all
        ${extra}
      '';
    };
  };

  box = net: {
    imports = [
      ../../modules/options.nix
      ../../modules/hardening/time.nix
    ];
    networking.hosts = hosts net;
    security.pki.certificateFiles = [ "${certificates}/ca.pem" ];
    virtualisation.qemu.options = [ "-rtc base=2020-01-01T00:00:00" ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-time";

  nodes = {
    servers = server 100 ''
      ntsserverkey /run/time.key
      ntsservercert ${certificates}/time.pem
    '';
    plainServers = server 150 "";
    box = box 100;
    fooled = box 150;
  };

  testScript = ''
    # chronyd reads the key as its own user, and only from a private file.
    servers.wait_for_unit("multi-user.target")
    servers.succeed("install -o chrony -g chrony -m 0400 ${certificates}/time.key /run/time.key")
    servers.succeed("systemctl restart chronyd")
    servers.wait_for_open_port(4460)
    plainServers.wait_for_unit("chronyd.service")

    with subtest("a box years behind takes the time from authenticated servers"):
        box.wait_for_unit("chronyd.service")
        box.wait_until_succeeds("chronyc -n tracking | grep -q 'Leap status.*Normal'", timeout=300)
        now = int(servers.succeed("date +%s"))
        assert abs(int(box.succeed("date +%s")) - now) < 30
        print(box.succeed("chronyc -N authdata"))
        sources = box.succeed("chronyc -N -c authdata").splitlines()
        assert len(sources) == ${toString (lib.length names)}, sources
        assert all(line.split(",")[1] == "NTS" for line in sources), sources

    with subtest("nothing else sets the clock"):
        box.fail("systemctl is-active systemd-timesyncd.service")
        box.fail("ss -Hlnu 'sport = :323' | grep -q .")

    with subtest("servers without NTS are not believed"):
        fooled.wait_for_unit("chronyd.service")
        fooled.succeed("sleep 60")
        print(fooled.succeed("chronyc -N authdata"))
        assert "Not synchronised" in fooled.succeed("chronyc -n tracking")
        assert fooled.succeed("date +%Y").strip() == "2020"
  '';
}
