# modules/hardening/var.nix on the real bind mounts. Root runs the planted
# program through /persist, which has to stay executable for the store, so a
# broken copy cannot pass for a refused one.
with subtest("nothing runs from /var, by either of its names"):
    for opt in ("nosuid", "nodev", "noexec"):
        assert opt in machine.succeed("findmnt -no OPTIONS /var").strip().split(","), opt
    shell = machine.succeed("readlink -f $(command -v bash)").strip()
    machine.succeed(f"install -m755 {shell} /var/lib/planted")
    machine.succeed("/persist/var/lib/planted -c true")
    for run in ("/var/lib/planted", "runuser -u shared -- /persist/var/lib/planted"):
        refused = machine.fail(f"{run} -c true 2>&1")
        assert "Permission denied" in refused, refused
    machine.succeed("rm /var/lib/planted")

