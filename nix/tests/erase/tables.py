# The Forum's file of tables through the backup, the erase and the restore of
# nix/tests/erase.nix, read before its own script.

FORUM = "/var/lib/losos-forum/forum.sqlite"


def leave_forum():
    """A file of tables of another account's, as the Forum's own."""
    machine.succeed(
        "install -d -o shared /var/lib/losos-forum",
        f"runuser -u shared -- sqlite3 {FORUM} \"create table posts (body text); insert into posts values ('{ROW}');\"",
    )


def use_the_forum_before_the_restore():
    """What a box that ran since holds: its own tables, the engine's files
    beside them, and the older file it was carried over from."""
    machine.succeed(
        "install -d -o shared /var/lib/losos-forum",
        f"runuser -u shared -- sqlite3 {FORUM} 'create table posts (body text)'",
        *(f"echo stale > {FORUM}{end}" for end in ("-wal", "-tshm", ".turso")),
        f"echo 'the older tables' > {FORUM}.before-turso",
        f"echo 'their log' > {FORUM}.before-turso-wal",
    )


def forum_came_back():
    machine.succeed(*(f"test ! -e {FORUM}{end}" for end in ("-wal", "-tshm", ".turso")))
    row = machine.succeed(f"sqlite3 {FORUM} 'select body from posts'")
    assert row.strip() == ROW, row
    assert machine.succeed(f"stat -c %U:%a {FORUM}").strip() == "shared:600"
    # The backup knew nothing of these, and they are still there.
    machine.succeed(
        f"grep -qx 'the older tables' {FORUM}.before-turso",
        f"grep -qx 'their log' {FORUM}.before-turso-wal",
    )


def damaged_forum_is_told():
    """The backup still copies all it can, and says which app is damaged."""
    # The box was erased and has made no backup of its own yet.
    assert api("GET", "/api/backup")["last"] is None
    machine.succeed(
        f"dd if=/dev/zero of={FORUM} bs=4096 seek=1 count=1 conv=notrunc status=none"
    )
    api("POST", "/api/backup/run")
    wait_job("failed")
    backup = api("GET", "/api/backup")
    assert "LosOS Forum is damaged" in backup["job"]["message"], backup
    assert len(backup["last"]["snapshot"]) == 64, backup
