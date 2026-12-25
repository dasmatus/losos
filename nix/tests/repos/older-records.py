# LosOS Repos's records as a build before Turso leaves them: a file SQLite
# made, whose newest rows are only in its log, as after a power cut.
RECORDS = "/var/lib/losos-repos/git.db"


def older_records(box, rows):
    """Put `rows` (SQL) into such a file, while LosOS Repos is stopped."""
    box.succeed(
        f"sqlite3 {RECORDS} \"VACUUM INTO '{RECORDS}.older'\"",
        f"rm -f {RECORDS} {RECORDS}-* {RECORDS}.turso {RECORDS}.before-turso*",
        f"mv {RECORDS}.older {RECORDS}",
        f"chown losos-repos:losos-repos {RECORDS}",
        f"chmod 0600 {RECORDS}",
        f"sqlite3 {RECORDS} '.dbconfig no_ckpt_on_close on' 'PRAGMA journal_mode = WAL' \"{rows}\"",
        f"test -s {RECORDS}-wal",
    )


def older_records_are_kept(box, issues):
    """The first start on Turso kept that file, log and all, beside its own."""
    kept = f"{RECORDS}.before-turso"
    box.succeed(f"grep -qx turso {RECORDS}.turso", f"test -s {kept}-wal")
    count = box.succeed(f"sqlite3 -readonly {kept} 'SELECT COUNT(*) FROM issues'")
    assert int(count) == issues, count


def starts_change_nothing(box):
    """Neither a second start nor a second import takes an issue in twice."""

    def tickets():
        box.succeed("systemctl stop losos-repos.service")
        return box.succeed(f"sqlite3 {RECORDS} 'SELECT COUNT(*) FROM tickets'")

    before = tickets()
    box.succeed("systemctl start losos-repos.service")
    box.wait_for_open_port(3000)
    assert tickets() == before
    box.succeed("systemctl start losos-repos-boards-import.service")
    assert tickets() == before
    box.succeed("systemctl start losos-repos.service")
    box.wait_for_open_port(3000)
