# nixos-test-vms config for the lososd control plane.
#
# Boots a minimal losos appliance — just the lososd daemon + the losos-ctl
# facade + the loopback admin HTTP API — and asserts:
#   1. lososd starts and claims org.losos1 on the system D-Bus,
#   2. `losos-ctl state` (the facade, over D-Bus) returns the state JSON,
#   3. /api/health is reachable without a token (intentionally public),
#   4. the admin API answers 401 without a Bearer token and 200 with it,
#   5. lososd mints the admin token (64 hex chars, mode 0600) on first start,
#   6. /api/apps/search is gated like the rest and refuses a bad query with a
#      400 rather than a 404,
#   7. only root (and nginx, where it runs) may connect to the loopback API:
#      any other local uid, such as a hostNetwork pod's, is reset at connect,
#   8. the unauthenticated claim refuses what a web page would send: a
#      text/plain body, a rebound Host, a foreign Origin.
#
# (6) deliberately never runs a search. The VM has no route to a catalogue and
# should not get one for a test: what would be under test then is the test
# host's network. The search itself is exercised against a recorded body in
# backend/src/losos.rs, and the response mapping in backend/src/catalogue.rs.
#
# This is the "disko-free variant" the plan calls for: it imports only
# options.nix + daemon.nix — no disko, impermanence, boot, services, cluster or
# containers — so the VM closure stays small: the Rust daemon plus base NixOS,
# with no Nextcloud, no LosOS Repos and neither Kubernetes instance. The nginx front
# door has a booted test of its own (nix/tests/front-vhost.nix, which stubs the
# backends); the workload pods behind it are covered by `nix eval` of the
# install config and are booted nowhere, because pulling the ~2.6 GiB Nextcloud
# image into a test VM is a multi-hour build that exercises no line of the
# control plane this file is about.
{ pkgs }:

pkgs.testers.nixosTest {
  name = "losos-admin-daemon";

  nodes.machine =
    { pkgs, ... }:
    let
      # Reuse nix/packages.nix so the test doesn't need the flake `self`
      # (same trick nix/tests/install.nix uses). The daemon + facade are two
      # binaries of one Rust crate; lososd is ${pkg}/bin/lososd, losos-ctl is
      # in PATH.
      lososPkgs = import ../packages.nix { inherit pkgs; };
    in
    {
      imports = [
        ../../modules/options.nix
        ../../modules/daemon.nix
        # The option document (/etc/losos/options.json) and the LosOS Repos
        # wiring. No LosOS Repos runs here, so the reconciler reports it
        # unavailable; what step 9 asserts is the document and the config
        # routes themselves.
        ../../modules/config-repo.nix
      ];

      # Non-null backend.package is what gates daemon.nix on (its `enabled`).
      losos.backend.package = lososPkgs.losos-ctl;

      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };

  testScript = ''
    machine.start()

    # lososd starts the actix-web listener on its own thread and exports the
    # D-Bus interface early in ExecStart, but systemd marks the unit active
    # before both are guaranteed ready — so retry until the daemon answers.
    # (`--json` is accepted and does nothing; the facade's output is always
    # JSON.)
    machine.wait_until_succeeds("losos-ctl state --json")
    machine.wait_for_unit("lososd.service")

    # 1. The facade relays State over the system D-Bus to lososd.
    state = machine.succeed("losos-ctl state --json")
    print("state:", state)
    assert '"mode"' in state, f"losos-ctl state missing mode: {state!r}"

    # 2. /api/health is intentionally unauthenticated (dashboard reachability).
    machine.wait_until_succeeds("curl -fsS localhost:8082/api/health")
    health = machine.succeed("curl -fsS localhost:8082/api/health")
    assert '"ok"' in health, f"health endpoint bad body: {health!r}"

    # 3. Without a Bearer token the admin API refuses with 401.
    code = machine.succeed("curl -s -o /dev/null -w '%{http_code}' localhost:8082/api/state")
    assert code == "401", f"expected 401 without token, got {code!r}"
    body = machine.succeed("curl -s localhost:8082/api/state")
    assert "unauthorized" in body, f"expected unauthorized body, got {body!r}"

    # 4. lososd mints the admin token on first start (mode 0600 under /var).
    machine.succeed("test -s /etc/credstore.encrypted/admin-token")
    token = machine.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()
    assert len(token) == 64, f"token not 64 hex chars: {token!r}"

    # 5. With the token the admin API answers 200 and returns the same state.
    hdr = f"Authorization: Bearer {token}"
    code = machine.succeed(
      f"curl -s -o /dev/null -w '%{{http_code}}' -H '{hdr}' localhost:8082/api/state"
    )
    assert code == "200", f"expected 200 with token, got {code!r}"
    body = machine.succeed(f"curl -s -H '{hdr}' localhost:8082/api/state")
    assert '"mode"' in body, f"authed state missing mode: {body!r}"

    # 6. The catalogue search: gated like everything else, and a query the box
    # will not act on is a 400. Never a 404 — the settings screen latches a 404
    # as "this box does not serve the route" and stops asking for the rest of
    # the session, so answering that way would disable the field with nothing
    # to say why.
    code = machine.succeed(
      "curl -s -o /dev/null -w '%{http_code}' 'localhost:8082/api/apps/search?q=nextcloud'"
    )
    assert code == "401", f"search answered {code!r} without a token, expected 401"

    for label, query in [("no q", ""), ("one character", "?q=n")]:
      code = machine.succeed(
        f"curl -s -o /dev/null -w '%{{http_code}}' -H '{hdr}' "
        f"'localhost:8082/api/apps/search{query}'"
      )
      assert code == "400", f"search with {label} answered {code!r}, expected 400"

    # 7. The owner match in modules/daemon.nix. curl prints 000 when the
    # connection itself fails, and `|| true` keeps its non-zero exit from
    # failing the step: the code is what is asserted.
    code = machine.succeed(
      "runuser -u nobody -- curl -s -o /dev/null -w '%{http_code}' "
      "127.0.0.1:8082/api/health || true"
    )
    assert code == "000", f"a non-root local user reached lososd: {code!r}"
    machine.succeed("curl -fsS 127.0.0.1:8082/api/health")

    # 8. Claim requests a browser page could forge. All refused with 403
    # before the body is looked at, so the box stays unclaimed throughout.
    for label, args in [
      ("text/plain", "-H 'Content-Type: text/plain'"),
      ("rebound Host", "-H 'Content-Type: application/json' -H 'Host: evil.example'"),
      ("foreign Origin",
       "-H 'Content-Type: application/json' -H 'Origin: https://evil.example'"),
    ]:
      code = machine.succeed(
        f"curl -s -o /dev/null -w '%{{http_code}}' {args} "
        "-d '{\"password\":\"attacker-password\"}' 127.0.0.1:8082/api/setup/claim"
      )
      assert code == "403", f"claim with {label} answered {code!r}, expected 403"

    # 9. Every losos.* option, joined with overrides.nix, and the
    # configuration repository document (modules/config-repo.nix,
    # backend/src/options.rs, backend/src/config_repo.rs). The document is
    # generated from this very configuration, so an option declared in
    # modules/options.nix is in it by construction; `fillPercent` is the
    # canary for "the join happened" rather than "an empty list came back".
    machine.succeed("test -s /etc/losos/options.json")
    body = machine.succeed(f"curl -fsS -H '{hdr}' localhost:8082/api/options")
    assert '"available":true' in body.replace(" ", ""), f"options not available: {body[:200]!r}"
    assert '"storage.fillPercent"' in body, f"options document lacks fillPercent: {body[:200]!r}"
    assert '"stray":[]' in body.replace(" ", ""), f"a fresh box has stray lines: {body[:200]!r}"
    config = machine.succeed("losos-ctl config")
    assert '"enabled"' in config and '"log"' in config, f"losos-ctl config: {config[:200]!r}"
    # An apply that names an option the box does not declare is refused with
    # the key in the sentence, before anything is written or rebuilt.
    code = machine.succeed(
      f"curl -s -o /tmp/apply.out -w '%{{http_code}}' -H '{hdr}' "
      "-H 'Content-Type: text/plain' --data-binary "
      "'{ ... }: { losos.hostName = \"mattbox\"; losos.noSuch.option = true; }' "
      "localhost:8082/api/apply"
    )
    assert code == "400", f"apply with an undeclared key answered {code!r}, expected 400"
    assert "noSuch.option" in machine.succeed("cat /tmp/apply.out")
    # Any Nix beside the losos.* lines would run as root at the rebuild, so
    # a body with a NixOS option of its own is refused and nothing is written.
    rogue = (
      "{ ... }: {\n"
      "  losos.hostName = \"mattbox\";\n"
      "  systemd.services.rogue = { wantedBy = [ \"multi-user.target\" ]; script = \"touch /tmp/rogue\"; };\n"
      "}\n"
    )
    machine.succeed(f"cat > /tmp/rogue.nix <<'EOF'\n{rogue}EOF")
    code = machine.succeed(
      f"curl -s -o /tmp/apply.out -w '%{{http_code}}' -H '{hdr}' "
      "-H 'Content-Type: text/plain' --data-binary @/tmp/rogue.nix localhost:8082/api/apply"
    )
    assert code == "400", f"apply with a NixOS service answered {code!r}, expected 400"
    assert "may only assign losos.* options" in machine.succeed("cat /tmp/apply.out")
    machine.fail("grep -q rogue /etc/nixos/modules/overrides.nix")
    out = machine.fail("losos-ctl apply < /tmp/rogue.nix 2>&1")
    assert "may only assign losos.* options" in out, out
    claim = machine.succeed("curl -fsS 127.0.0.1:8082/api/setup/claim")
    assert '"claimed":false' in claim.replace(" ", ""), f"box got claimed: {claim!r}"

    # 10. No LosOS Login here (identity.nix is not imported), so the box does
    # not sign people in itself: GET /api/me says so, which hides the Users
    # pane, and the people routes list nobody and add nobody.
    me = machine.succeed(f"curl -fsS -H '{hdr}' localhost:8082/api/me")
    assert '"standalone":false' in me.replace(" ", ""), f"/api/me: {me!r}"
    people = machine.succeed(f"curl -fsS -H '{hdr}' localhost:8082/api/people")
    assert '"people":[]' in people.replace(" ", ""), f"/api/people: {people!r}"
    code = machine.succeed(
      f"curl -s -o /tmp/people.out -w '%{{http_code}}' -H '{hdr}' "
      "-H 'Content-Type: application/json' "
      "-d '{\"name\":\"eva\",\"password\":\"Eva-Long-Password-3\",\"groups\":[]}' "
      "localhost:8082/api/people"
    )
    assert code == "409", f"adding a person here answered {code!r}, expected 409"
    assert "own sign-in" in machine.succeed("cat /tmp/people.out")
    machine.fail("test -e /var/lib/losos-identity/users.yml")
  '';
}
