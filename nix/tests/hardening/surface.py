# modules/hardening/{kernel,setuid}.nix on the `hardened` node, each held
# against the `plain` one so a missing program cannot pass for a blocked one.
with subtest("the added kernel settings are in force"):
    cmdline = hardened.succeed("cat /proc/cmdline")
    for param in ("proc_mem.force_override=never", "ia32_emulation=0"):
        assert param in cmdline, f"missing kernel param {param}: {cmdline!r}"
    assert sysctl(hardened, "vm.mmap_rnd_bits") == "32"
    assert sysctl(hardened, "net.ipv4.tcp_rfc1337") == "1"
    for opt in ("nosuid", "nodev", "noexec"):
        assert opt in hardened.succeed("findmnt -no OPTIONS /proc"), opt

with subtest("a process cannot write its own read-only memory through /proc"):
    assert "written" in plain.succeed("write-read-only")
    assert "refused" in hardened.succeed("write-read-only")

with subtest("a 32-bit program does not run"):
    plain.succeed("hello-32")
    hardened.fail("hello-32")

with subtest("only the setuid programs something needs are left"):
    find_setuid = "find /run/wrappers/bin/ -perm -4000 -printf '%f\\n' | sort"
    assert "sudo" in plain.succeed(find_setuid).split()
    left = set(hardened.succeed(find_setuid).split())
    print(f"setuid programs left: {sorted(left)}")
    gone = {"sudo", "sudoedit", "su", "sg", "newgrp", "chsh", "passwd", "mount.cifs", "pkexec"}
    assert not left & gone, left
    assert left <= {"mount", "umount", "unix_chkpwd", "fusermount", "fusermount3"}, left
    # Rootless Docker and Podman map their sub-ids with these.
    hardened.succeed("getcap /run/wrappers/bin/newuidmap | grep -q cap_setuid")
    hardened.succeed("getcap /run/wrappers/bin/newgidmap | grep -q cap_setgid")
