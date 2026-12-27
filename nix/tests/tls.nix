# nixos-test-vms config for the appliance's self-signed certificate
# (modules/tls.nix) and the binary cache wiring (modules/cache.nix).
#
# Two subjects in one VM because both are "did this setting actually reach the
# running system", and booting a second appliance to read a second config file
# is not worth the minute.
#
# The certificate matters for a reason beyond tidiness: WebAuthn refuses to run
# outside a secure context, so passkeys are impossible until :443 works. It also
# ends two limitations docs/security-model.md accepts today, the admin token and
# every app login crossing the LAN in clear text.
#
# What is asserted here is the shape of the certificate rather than the front
# door's behaviour. Whether the admin surface stays LAN-only over TLS belongs
# with the rest of that guard in nix/tests/front-vhost.nix.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
in

pkgs.testers.nixosTest {
  name = "losos-tls";

  nodes.machine =
    { ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/cache.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
      ];

      losos.hostName = "mattbox";
      losos.backend.package = lososPkgs.losos-ctl;
      losos.cache.substituters = [ "https://proxy.example.test" ];
      losos.cache.trustedPublicKeys = [ "losos-test-1:4t3mjPiiE7RZHBk3znPi0mq4uP5RY630YXAapAWe708=" ];

      # modules/tls.nix attaches its listener to the front vhost, which
      # modules/containers.nix owns. That module drags in the whole workload
      # stack, so the vhost is declared here instead and the TLS module layers
      # onto it exactly as it would there.
      services.nginx = {
        enable = true;
        virtualHosts."losos-front".locations."/".return = "200 'losos'";
      };

      # For the test script's own inspection of the certificate. The generator
      # unit gets openssl from its `path` in modules/tls.nix and does not need
      # this; only the assertions below do.
      environment.systemPackages = [ pkgs.openssl ];

      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };

  testScript = ''
    machine.start()
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("losos-tls-cert.service")
    machine.wait_for_unit("nginx.service")

    CERT = "/var/lib/losos-tls/cert.pem"
    KEY = "/var/lib/losos-tls/key.pem"


    def fingerprint():
        return machine.succeed(f"openssl x509 -in {CERT} -noout -fingerprint -sha256").strip()

    with subtest("the key is readable by nginx and nobody else"):
        # 0640 root:nginx, not 0600 root. NixOS runs the whole nginx unit as the
        # nginx user rather than starting as root and dropping privileges, so a
        # root-only key is one nginx cannot load -- and it fails at the
        # `nginx -t` in ExecStartPre, before anything serves at all.
        assert machine.succeed(f"stat -c %a {KEY}").strip() == "640", \
            "the private key mode is wrong for a unit that runs as nginx"
        assert machine.succeed(f"stat -c %U:%G {KEY}").strip() == "root:nginx", \
            "the private key is not group-readable by nginx"
        assert machine.succeed(f"stat -c %a {CERT}").strip() == "644", \
            "the certificate is not readable; the wizard has to serve it"

        # Its own directory, not /var/lib/losos/tls. modules/daemon.nix owns
        # that one at 0700 root so state.json stays root-only, which makes
        # anything beneath it unreadable to nginx no matter its own mode.
        assert machine.succeed("stat -c %a /var/lib/losos-tls").strip() == "750"
        machine.succeed("stat -c %a /var/lib/losos | grep -qx 700")

    with subtest("it names the appliance in a SAN, not only a CN"):
        # This is the assertion worth having. Every browser released this decade
        # ignores the Common Name and matches subjectAltName, so a certificate
        # carrying only a CN fails to validate while looking entirely correct in
        # `openssl x509` output.
        text = machine.succeed(f"openssl x509 -in {CERT} -noout -text")
        assert "DNS:mattbox.local" in text, f"no SAN for the mDNS name:\n{text}"
        assert "DNS:localhost" in text, f"no SAN for localhost:\n{text}"
        assert "IP Address:127.0.0.1" in text, f"no SAN for loopback:\n{text}"

    with subtest("it is valid for two years, not ninety days"):
        # Renewal here is a person re-trusting the certificate on every device
        # they own. Nothing on this box can run certbot and nothing can prompt
        # them, so a short lifetime would mean an appliance that quietly stops
        # answering on :443.
        start = machine.succeed(f"date -d \"$(openssl x509 -in {CERT} -noout -startdate | cut -d= -f2)\" +%s")
        end = machine.succeed(f"date -d \"$(openssl x509 -in {CERT} -noout -enddate | cut -d= -f2)\" +%s")
        days = (int(end.strip()) - int(start.strip())) // 86400
        assert 725 <= days <= 735, f"certificate is valid {days} days, expected ~730"

    with subtest("HTTPS serves, and the certificate validates against itself"):
        machine.wait_for_open_port(443)
        # --cacert rather than -k: this proves the served certificate is the one
        # on disk, which is what the owner will trust. -k would pass against any
        # certificate at all, including a wrong one.
        out = machine.succeed(
            f"curl -sS --cacert {CERT} --resolve mattbox.local:443:127.0.0.1"
            " https://mattbox.local/"
        )
        assert "losos" in out, f"HTTPS did not serve the vhost: {out!r}"

    with subtest("the handshake is post-quantum, and classical clients still get in"):
        # modules/tls-groups.nix: a client that offers the X25519MLKEM768
        # hybrid gets it, and one that offers only X25519 or P-256 is still
        # served, on TLS 1.3 and 1.2 alike.
        hello = "openssl s_client -connect 127.0.0.1:443 -servername mattbox.local -brief"
        pq = machine.succeed(f"{hello} -groups X25519MLKEM768:X25519 </dev/null 2>&1")
        assert "Negotiated TLS1.3 group: X25519MLKEM768" in pq, pq
        for group, key in [("X25519", "X25519"), ("P-256", "prime256v1")]:
            old = machine.succeed(f"{hello} -groups {group} </dev/null 2>&1")
            assert "Peer Temp Key:" in old and key in old, old
        tls12 = machine.succeed(f"{hello} -tls1_2 </dev/null 2>&1")
        assert "Protocol version: TLSv1.2" in tls12, tls12
        conf = machine.succeed("cat $(systemctl cat nginx | grep -o '/nix/store/[^ ]*nginx.conf' | head -1)")
        assert conf.count("ssl_ecdh_curve X25519MLKEM768:") == 2, conf

    with subtest("plain HTTP still serves"):
        # :443 is useless until the owner has trusted the certificate, and the
        # page that hands it to them is served over :80. Closing :80 would make
        # the appliance unreachable for exactly the people who have not set it
        # up yet.
        machine.wait_for_open_port(80)
        assert "losos" in machine.succeed("curl -sS http://127.0.0.1/")

    with subtest("the certificate is stable across a restart"):
        # The unit re-checks the pair on every run and keeps a usable one.
        # Minting a new certificate on every boot would make the owner's
        # devices reject the appliance after any reboot, with nothing saying why.
        before = fingerprint()
        machine.succeed("systemctl restart losos-tls-cert.service")
        assert fingerprint() == before, "the certificate was regenerated; every trusted device breaks"

    with subtest("a pair cut off by a power cut is remade"):
        # What happened on a real box: a power cut during the first write left
        # both files empty, and the generator, which ran only when the
        # certificate was absent, never ran again, so nginx never started.
        before = fingerprint()
        machine.succeed(f": > {CERT}", f": > {KEY}")
        machine.succeed("systemctl restart losos-tls-cert.service", "systemctl reload-or-restart nginx.service")
        machine.wait_for_open_port(443)
        assert fingerprint() != before, "the empty pair was kept"
        out = machine.succeed(f"curl -sS --cacert {CERT} --resolve mattbox.local:443:127.0.0.1 https://mattbox.local/")
        assert "losos" in out, f"HTTPS did not serve after the remake: {out!r}"

    with subtest("a key that does not belong to the certificate is remade with it"):
        before = fingerprint()
        machine.succeed(f"openssl genrsa -out {KEY}.other 2048", f"cp {KEY}.other {KEY}", f"rm {KEY}.other")
        machine.succeed("systemctl restart losos-tls-cert.service", "systemctl reload-or-restart nginx.service")
        machine.wait_for_open_port(443)
        assert fingerprint() != before, "the mismatched pair was kept"

    with subtest("the binary cache reached the running nix"):
        # Eight files in this repo discussed "our own binary cache" and none
        # configured a substituter, so a fresh install built the 2.3 GiB
        # container image on the target. Assert the setting is in force rather
        # than merely written down.
        conf = machine.succeed("nix --extra-experimental-features nix-command config show")
        assert "proxy.example.test" in conf, f"substituter not in force:\n{conf}"
        assert "losos-test-1:" in conf, f"public key not trusted:\n{conf}"
        # cache.nixos.org still serves most of any closure here; ours is added,
        # not substituted for it.
        assert "cache.nixos.org" in conf, "the upstream cache was replaced rather than extended"
        assert "always-allow-substitutes = true" in conf, f"substitution not forced:\n{conf}"
        # A miss at every substituter must fail, not compile on the medium.
        assert "fallback = false" in conf, f"fallback is still on:\n{conf}"
        # flake.nix carries the same cache in its nixConfig, and nix asks y/N
        # for each of those settings on first evaluation, defaulting to no
        # (libflake/config.cc). Off, an unattended install answers no and the
        # install closure is built from source.
        assert "accept-flake-config = true" in conf, f"the flake's cache would be dropped at the prompt:\n{conf}"
        # A user in allowed-users but not trusted-users may pass as a
        # substituter only a URL listed in trusted-substituters; anything else
        # is answered "ignoring untrusted substituter".
        trusted = [line for line in conf.splitlines() if line.startswith("trusted-substituters")]
        assert trusted and "proxy.example.test" in trusted[0], (
            f"the proxy is not a trusted substituter for ordinary users: {trusted}"
        )
  '';
}
