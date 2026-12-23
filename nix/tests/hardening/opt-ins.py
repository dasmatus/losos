# Every opt-in flag, on the `full` node (../hardening.nix).
with subtest("every opt-in flag can be on at once"):
    full.wait_for_unit("lososd.service")
    full.wait_until_succeeds("losos-ctl state --json")
    full.wait_for_unit("nginx.service")
    full.wait_until_succeeds("curl -fsS localhost:8082/api/health")
    # And the container runtime's kernel surface survives them too.
    full.succeed("modprobe overlay")
    full.succeed("modprobe br_netfilter")

with subtest("graphene-hardened malloc is actually loaded"):
    # The path is `/etc/ld-nix.so.preload`, NOT the glibc-standard
    # `/etc/ld.so.preload`: nixpkgs' malloc module writes the former and
    # NixOS' patched loader is what reads it. Asserting the standard path
    # passes vacuously on a box where the allocator is off and fails on one
    # where it is on, which is exactly backwards.
    #
    # Worth knowing what this does NOT cover: Docker and containerd are
    # static Go binaries and ignore preloading entirely, and a container has
    # its own rootfs and therefore its own (absent) preload file. So this
    # hardens the host's dynamically linked processes — nginx, resolved,
    # lososd — and nothing inside a container.
    preload = full.succeed("cat /etc/ld-nix.so.preload")
    assert "hardened_malloc" in preload, f"ld-nix.so.preload: {preload!r}"

with subtest("AppArmor is enforcing"):
    full.succeed("test -d /sys/kernel/security/apparmor")
    assert full.succeed("aa-enabled").strip() == "Yes"

with subtest("SMT is off"):
    assert "nosmt" in full.succeed("cat /proc/cmdline")
    assert full.succeed("cat /sys/devices/system/cpu/smt/control").strip() in (
        "off", "forceoff", "notsupported",
    )

with subtest("usbguard runs"):
    full.wait_for_unit("usbguard.service")
