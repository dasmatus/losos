# The steps of nix/tests/sheets-carry.nix.
import json
import shlex

BOOK = "00000000000000aa"
SHEET = "00000000000000bb"
QTY = "0000000000000002"
FOLDER = "/var/lib/losos-sheets"
FILE = f"{FOLDER}/{BOOK}.db"
ROWS = f"workbooks/{BOOK}/sheets/{SHEET}/rows"
CELLS = f"workbooks/{BOOK}/sheets/{SHEET}/cells"
STRAY = f"{FOLDER}/00000000000000cc.db"
BROKEN = f"{FOLDER}/00000000000000ee.db"


def sheets(path, body=None):
    """Ask LosOS Sheets on its own socket, as nginx does."""
    call = f"curl -fsS --unix-socket /run/losos-sheets/http.sock http://box/sheets/api/{path}"
    if body is not None:
        call += f" -X PUT -H 'Content-Type: application/json' --data-binary {shlex.quote(json.dumps(body))}"
    return json.loads(machine.succeed(call))


def quantity(row):
    """The number in the row's Qty column, or None without such a row."""
    found = [r for r in sheets(ROWS) if r["_row"] == row]
    return found[0]["cells"]["Qty"]["value"] if found else None


def assert_old_workbook():
    """Every cell and style of old-workbook.sql is there, and nothing else."""
    assert sheets("workbooks") == [{"id": BOOK, "name": "Household budget"}]
    item = "Nájom 🏠"
    quoted = "It's \"quoted\""
    empty = {"raw": None, "value": None}
    rows = sheets(ROWS)
    found = [(r["_row"], *(r["cells"][c] for c in ("c0", "c1", "c2"))) for r in rows]
    assert found == [
        (
            1,
            {"raw": item, "value": item, "style": {"bold": True}},
            {"raw": 2, "value": 2},
            {"raw": "=Qty*12.5", "value": 25},
        ),
        (2, {"raw": quoted, "value": quoted}, empty, empty),
    ], rows


def assert_private():
    """The folder is LosOS Sheets' own, and nobody else reads a workbook."""
    machine.succeed(
        f'test -z "$(find {FOLDER} ! -user losos-sheets)"',
        f'test -z "$(find {FOLDER} -name \'*.db\' -perm /o=r)"',
    )


def start_sheets():
    machine.succeed("systemctl start losos-sheets.service")
    machine.wait_for_file("/run/losos-sheets/http.sock")
    machine.wait_until_succeeds(
        "curl -fsS --unix-socket /run/losos-sheets/http.sock http://box/sheets/api/health"
    )


def api(method, path, body=None):
    """Ask lososd, with the box's own token."""
    token = "$(systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -)"
    call = f'curl -fsS -X {method} -H "Authorization: Bearer {token}" http://127.0.0.1:8082{path}'
    if body is not None:
        call += f" -H 'Content-Type: application/json' --data-binary {shlex.quote(json.dumps(body))}"
    out = machine.succeed(call)
    return json.loads(out) if out.strip() else None


def job_done(state="done"):
    """Wait for the running backup or restore, insist on how it ended, and
    return its log."""

    def ended(_last):
        return api("GET", "/api/backup")["job"]["state"] in ("done", "failed")

    retry(ended, timeout_seconds=600)
    job = api("GET", "/api/backup")["job"]
    log = machine.succeed("cat /var/lib/losos-backup/job.log")
    assert job["state"] == state, f"{job}\n{log}"
    return log


def boot():
    machine.start()
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_open_port(9000)
    machine.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
    machine.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")


boot()

with subtest("an older build's workbook, its last changes only in the log"):
    machine.succeed(
        f"install -d -m 0700 -o losos-sheets -g losos-sheets {FOLDER}",
        f"(echo .dbconfig no_ckpt_on_close on; cat /etc/old-workbook.sql) | runuser -u losos-sheets -- sh -c 'umask 0027; exec sqlite3 {FILE}'",
        f"test -s {FILE}-wal",
        f"sha256sum < {FILE} > /root/old.sha",
    )

with subtest("a backup before the new build opened it"):
    machine.succeed(
        "rc alias set local http://127.0.0.1:9000 boxbackup boxbackup-secret-123",
        "rc bucket create local/box-backups",
    )
    api("POST", "/api/backup/target", {
        "endpoint": "http://127.0.0.1:9000",
        "bucket": "box-backups",
        "region": "us-east-1",
        "accessKeyId": "boxbackup",
        "secretAccessKey": "boxbackup-secret-123",
    })
    code = api("GET", "/api/recovery")["code"]
    api("POST", "/api/backup/run")
    job_done()
    machine.succeed(f"sha256sum < {FILE} | cmp - /root/old.sha")

with subtest("the new build opens it with every cell and keeps the old file"):
    start_sheets()
    assert_old_workbook()
    assert_private()
    machine.succeed(
        f"sha256sum < {FILE}.before-turso | cmp - /root/old.sha",
        f'test "$(sqlite3 -readonly {FILE}.before-turso \'select name from sheets_list\')" = Costs',
    )

with subtest("an edit is there after the power goes"):
    # The bucket's keys go to the disk first, so that only the edit rides on
    # LosOS Sheets' own writing.
    machine.succeed("sync")
    sheets(CELLS, {"row": 1, "field": QTY, "value": 7})
    machine.crash()
    boot()
    start_sheets()
    assert quantity(1) == 7

with subtest("the older backup goes back over the newer workbook"):
    machine.succeed(f"install -m 0600 -o losos-sheets -g losos-sheets {FILE} {STRAY}")
    api("POST", "/api/backup/restore", {"code": code})
    job_done()
    machine.wait_for_unit("losos-sheets.service")
    machine.wait_for_file("/run/losos-sheets/http.sock")
    # The folder goes back as the backup had it.
    machine.fail(f"test -e {STRAY}")
    assert_old_workbook()
    assert_private()
    sheets(CELLS, {"row": 1, "field": QTY, "value": 8})
    assert quantity(1) == 8
    # That backup held no kept file: LosOS Sheets makes it again when it
    # reads the restored workbook.
    machine.succeed(
        f'test "$(sqlite3 -readonly {FILE}.before-turso \'select name from sheets_list\')" = Costs'
    )

with subtest("a backup while someone types is a whole workbook"):
    body = f'{{\\"row\\":$n,\\"field\\":\\"{QTY}\\",\\"value\\":$n}}'
    machine.succeed(
        "cat > /root/type.sh <<'END'\n"
        "for n in $(seq 100 100000); do\n"
        "  curl -fsS --unix-socket /run/losos-sheets/http.sock -X PUT -H 'Content-Type: application/json'"
        f' --data-binary "{body}" http://box/sheets/api/{CELLS} >/dev/null || exit 1\n'
        "  echo $n > /root/typed\n"
        "done\n"
        "END",
        "systemd-run --unit=typing --setenv=PATH=$PATH bash /root/type.sh",
    )
    machine.succeed(
        f"(printf 'SQLite format 3\\0'; head -c 9000 /dev/zero | tr '\\0' x) > {BROKEN}",
        f"chmod 0600 {BROKEN}; chown losos-sheets:losos-sheets {BROKEN}",
        f"sha256sum < {BROKEN} > /root/broken.sha",
    )
    machine.wait_until_succeeds("test $(cat /root/typed) -ge 110")
    before = int(machine.succeed("cat /root/typed"))
    api("POST", "/api/backup/run")
    log = job_done("failed")
    assert "workbook 00000000000000ee is damaged" in log, log
    machine.succeed("systemctl is-active typing.service", "systemctl stop typing.service")
    after = int(machine.succeed("cat /root/typed"))
    assert after > before, "nobody typed during the backup"
    machine.succeed(f"rm {BROKEN}")
    sheets(CELLS, {"row": 100, "field": QTY, "value": 5})
    api("POST", "/api/backup/restore", {"code": code})
    job_done()
    machine.wait_for_unit("losos-sheets.service")
    machine.wait_for_file("/run/losos-sheets/http.sock")
    numbers = [r["_row"] for r in sheets(ROWS) if r["_row"] >= 100]
    # Every edit confirmed before the copy, and none missing in between.
    assert numbers == list(range(100, 100 + len(numbers))), numbers
    assert before <= numbers[-1] <= after + 1, (before, numbers[-1], after)
    assert quantity(100) == 100
    machine.succeed(f"sha256sum < {BROKEN} | cmp - /root/broken.sha")
    assert_private()
