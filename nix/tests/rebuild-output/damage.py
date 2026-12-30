# The configuration repository through a power cut, damage and a full disk.
# Spliced into rebuild-output.nix after its first Apply, with `get`, `auth`.
#
# The flake here builds nothing: it stops with the host name it read from
# modules/overrides.nix, so that message on the page is proof that Nix read
# the repository and the owner's setting in it.
FLAKE = """{
  outputs = _: {
    nixosConfigurations.install.config.system.build =
      throw "read as ${(import ./modules/overrides.nix { }).losos.hostName}";
  };
}
"""
GIT = "git -C /etc/nixos"
EMPTY = "find /etc/nixos/.git/objects /etc/nixos/.git/refs -type f -empty"


def apply_name(name):
    """Apply the host name `name` and return the finished rebuild's message."""
    settings = f'_:\n{{\n  losos.hostName = "{name}";\n}}\n'
    box.succeed(f"cat > /tmp/overrides.nix <<'EOF'\n{settings}EOF")
    box.succeed(
        f"curl -fsS {auth} -H 'Content-Type: text/plain' "
        "--data-binary @/tmp/overrides.nix localhost:8082/api/apply"
    )
    retry(lambda _: get("/api/status")["state"] == "failed", timeout_seconds=300)
    message = get("/api/status")["message"]
    print(message)
    return message


box.succeed(f"cat > /etc/nixos/flake.nix <<'EOF'\n{FLAKE}EOF")

with subtest("a power cut seconds after an Apply leaves the repository whole"):
    box.succeed("mkdir /root/plain && git -C /root/plain init -q && sync")
    assert "read as first-losos" in apply_name("first-losos")
    # An ordinary commit beside it, for comparison.
    box.succeed(
        "cd /root/plain && seq 100 > file && git add -A "
        "&& git -c user.name=t -c user.email=t@t commit -qm plain"
    )
    # ext4 writes its journal every 5 s and file contents after 30 s: in
    # between, a file exists on the disk and is empty.
    time.sleep(12)
    box.crash()
    box.start()
    box.wait_for_open_port(8082, timeout=1200)
    print("ordinary commit:", box.execute("git -C /root/plain fsck 2>&1 | head -3"))
    assert box.succeed(EMPTY) == "", "the power cut emptied files"
    box.succeed(f"{GIT} fsck")
    assert "read as second-losos" in apply_name("second-losos")

for damage in [
    ": > /etc/nixos/.git/refs/heads/$(git -C /etc/nixos branch --show-current)",
    ": > /etc/nixos/.git/HEAD",
    ": > /etc/nixos/.git/index",
    "cd /etc/nixos/.git/objects && c=$(git rev-parse HEAD) "
    "&& f=${c:0:2}/${c:2} && rm -f $f && : > $f",
    # `.git` is whole here, and only a file Nix reads was emptied.
    ": > /etc/nixos/flake.nix",
    # The same, after a commit recorded the empty file as a change.
    ": > /etc/nixos/flake.nix && cd /etc/nixos && git add -A && git "
    "-c user.name=losos -c user.email=lososd@localhost commit -qm 'Uncommitted changes'",
]:
    with subtest(f"an Apply repairs the damage and goes through: {damage}"):
        box.succeed(damage)
        # What the owner saw before: Nix cannot read the configuration.
        box.fail("nix eval --impure /etc/nixos#nixosConfigurations --apply builtins.attrNames")
        name = f"repaired-{box.succeed('date +%s').strip()}"
        assert f"read as {name}" in apply_name(name)
        box.succeed(f"{GIT} fsck")
        assert box.succeed(f"{GIT} status --porcelain") == ""
        assert "Change" in box.succeed(f"{GIT} log --format=%s")

with subtest("settings that were emptied are read from the repository"):
    box.succeed(": > /etc/nixos/modules/overrides.nix")
    assert get("/api/settings")["hostName"] == name

with subtest("a full disk is not taken for damage, and the history stays"):
    commits = int(box.succeed(f"{GIT} rev-list --count HEAD"))
    box.succeed("fallocate -l $(df --output=avail -B1 / | tail -1) /fill || true")
    box.execute("dd if=/dev/zero of=/fill2 bs=4k oflag=direct")
    box.execute(
        f"curl -sS {auth} -H 'Content-Type: text/plain' "
        "--data-binary @/tmp/overrides.nix localhost:8082/api/apply >&2"
    )
    assert int(box.succeed(f"{GIT} rev-list --count HEAD")) >= commits
    box.succeed("rm -f /fill /fill2")
    assert "read as roomy-losos" in apply_name("roomy-losos")
    box.succeed(f"{GIT} fsck")
    assert int(box.succeed(f"{GIT} rev-list --count HEAD")) > commits
