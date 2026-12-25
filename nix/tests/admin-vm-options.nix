# Step 9 of nix/tests/admin-vm.nix: the option document lososd serves and the
# applies it refuses. A piece of that test's script, spliced in by it; it uses
# the test's `machine` and the Bearer header `hdr`.
''
  # 9. Every losos.* option, joined with overrides.nix, and the
  # configuration repository document (modules/config-repo.nix,
  # backend/state-core/src/options.rs, backend/src/config_repo.rs). The document is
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
''
