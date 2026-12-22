# What nix/tests/search-actions.nix checks, after home-seed.py; each @name@ is
# filled in by the Nix file.

with subtest("the search offers what the box can do, and starts it where it happens"):
    laptop.wait_until_succeeds(
        f"curl -sfk -m 10 -H 'Cookie: {matus}' {BASE}/api/chat/people | jq -e .people", timeout=900)
    capture("@after@", "after")
    if BEFORE:
        box.succeed("/run/booted-system/specialisation/before/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)
        capture("@previous@", "before")
        box.succeed("/run/booted-system/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)

with subtest("a folder made from Storage, and an issue made urgent, on the box itself"):
    capture("@act@", "act")
    box.succeed("test -d /var/lib/losos-cloud/notshared/files/Harvest")
    first = call("/tracker/issues/GAR-1", token=owner, local=True)
    assert first["priority"] == 1, first
