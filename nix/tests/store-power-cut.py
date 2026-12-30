import json
import time

LIB = """{ outputs = _: { answer = import ./answer.nix; }; }"""
CONFIG = """{
  inputs.lib.url = "git+file:///srv/lib";
  outputs = { lib, ... }: { answer = lib.answer; };
}"""
COMMIT = "git add -A && git -c user.name=t -c user.email=t@t commit -qm made"
READ = "nix eval --impure --raw git+file:///etc/nixos#answer 2>&1"


def configure(box):
    """A configuration and its input, both on the disk before Nix reads them."""
    box.wait_for_unit("multi-user.target")
    box.succeed(
        "mkdir -p /srv/lib /etc/nixos && cd /srv/lib && git init -q "
        f"&& echo '{LIB}' > flake.nix && echo '\"whole\"' > answer.nix && {COMMIT}"
    )
    box.succeed(
        f"cd /etc/nixos && git init -q && echo '{CONFIG}' > flake.nix "
        f"&& git add -A && nix flake lock && {COMMIT} && sync"
    )


def read(box):
    """What Nix says about the configuration."""
    said = box.execute(READ)[1]
    print(box.name, said)
    return said


start_all()
for box in [durable, plain]:
    configure(box)
for box in [durable, plain]:
    # As a build does: only what a build needs is copied into the store.
    box.succeed("nix flake archive git+file:///etc/nixos")
    assert "whole" in read(box)

# ext4 writes its journal every 5 s and file contents after 30 s.
time.sleep(12)
for box in [durable, plain]:
    box.crash()
start_all()
for box in [durable, plain]:
    box.wait_for_unit("multi-user.target")

with subtest("what Nix fetched is whole after a power cut"):
    assert "whole" in read(durable)

with subtest("without the setting it is empty, until it is fetched again"):
    assert "syntax error, unexpected end of file" in read(plain)
    # The nightly clean-up deletes what no system holds.
    made = json.loads(plain.succeed("nix flake archive --json git+file:///etc/nixos"))
    plain.succeed(f"nix-store --delete {made['inputs']['lib']['path']}")
    assert "whole" in read(plain)
