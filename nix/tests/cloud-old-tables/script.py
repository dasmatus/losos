import json
import shlex

API = "http://127.0.0.1:8082"
ROOT = "/var/lib/losos-cloud"
DAV = "http://box/remote.php/dav/files/notshared"
# The password a laptop got from the older build: 72 letters.
DEVICE = "notshared:" + "oldlaptop" * 8
TABLES = (f"{ROOT}/cloud.db", f"{ROOT}/.mesh/mesh.db")


def dav(args):
    """One call to LosOS Cloud's socket as the laptop."""
    return f"curl -sSf --unix-socket /run/losos-cloud/http.sock -u {DEVICE} {args}"


def tables(name, question):
    return box.succeed(f"cloud-tables {name} {shlex.quote(question)}").strip()


def lososd(token, person, path, body=None):
    data = "" if body is None else "-H 'Content-Type: application/json' -d " + shlex.quote(json.dumps(body))
    return json.loads(box.succeed(
        f"curl -sSf -H 'Authorization: Bearer {token}' -H 'X-Losos-As: {person}' {data} {API}{path}"
    ))


def ready():
    box.wait_for_unit("losos-cloud.service")
    box.wait_until_succeeds("curl -sSf --unix-socket /run/losos-cloud/http.sock http://box/status.php", timeout=300)


def older_files():
    """What an older build leaves, its last rows still in the log."""
    box.succeed(
        f"install -d -m 0700 -o losos-cloud -g losos-cloud {ROOT} {ROOT}/.mesh {ROOT}/notshared {ROOT}/notshared/files",
        f"printf '# Booth plan\\n' > '{ROOT}/notshared/files/Booth plan.md'",
        f"old-build {TABLES[0]} {OLD}/files.sql {OLD}/apps.sql",
        f"old-build {TABLES[1]} {OLD}/mesh.sql",
        f"chown -R losos-cloud:losos-cloud {ROOT}",
        *(f"test -s {file}-wal" for file in TABLES),
    )


def boards_are_in():
    report = json.loads(box.succeed("cat /var/lib/losos-repos/boards/import.json"))
    assert report["complete"] is True, report
    assert (report["report"]["boards"], report["report"]["cards"]) == (1, 1), report
    # The copy it read is gone again.
    box.fail("ls -d /var/lib/losos-repos/boards/cloud.db* /var/tmp/losos-boards.*")


def all_owned_by_the_service():
    strangers = box.succeed(f"find {ROOT} ! -user losos-cloud").split()
    assert strangers == [], strangers


boot(box)
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)

with subtest("an update while the older LosOS Cloud is writing"):
    new = box.succeed("readlink -f /run/current-system").strip()
    older_files()
    box.succeed(f"{new}/specialisation/older/bin/switch-to-configuration test")
    box.succeed("systemctl start losos-cloud.service")
    beat = f"sqlite3 -readonly {TABLES[0]} \"SELECT value FROM meta WHERE key = 'beat'\""
    box.wait_until_succeeds(f"{beat} | grep .", timeout=60)
    # What a rebuild runs: it ends with 4 when a unit fails.
    box.succeed(f"{new}/bin/switch-to-configuration test")
    ready()
    assert box.succeed("systemctl --failed --plain --no-legend").strip() == ""
    # The last row the older one wrote came along.
    assert int(tables("cloud.db", "SELECT value FROM meta WHERE key = 'beat'")) > 0
    boards_are_in()

with subtest("an older build's files, their last rows still in the log"):
    box.succeed("systemctl stop losos-cloud.service losos-repos.service")
    box.succeed(f"rm -rf {ROOT} /var/lib/losos-repos")
    older_files()

with subtest("the server and the photo pass open them at the same moment"):
    box.succeed("systemctl start losos-cloud.service losos-cloud-photos.service")
    ready()
    box.succeed("systemctl show -P NRestarts losos-cloud.service | grep -x 0")
    for file in TABLES:
        box.succeed(f"test -s {file}.before-turso")
    all_owned_by_the_service()

with subtest("the device, the file's id and the rest are what they were"):
    assert box.succeed(dav(f"'{DAV}/Booth%20plan.md'")) == "# Booth plan\n"
    assert tables("cloud.db", "SELECT id FROM files WHERE path = 'Booth plan.md'") == "41"
    assert tables("cloud.db", "SELECT value FROM meta WHERE key = 'instance'") == "ocoldbuild01"
    assert tables("cloud.db", "SELECT original FROM trash") == "Old banner.md"
    assert "Farmers market" in tables("cloud.db", "SELECT data FROM dav_object")
    assert tables(".mesh/mesh.db", "SELECT key FROM pins WHERE name = 'labbox.local'") == "old-key"

with subtest("LosOS Repos takes the boards in while LosOS Cloud has them open"):
    box.succeed("systemctl start losos-repos-boards-import.service")
    boards_are_in()
    box.succeed("systemctl is-active losos-cloud.service")

with subtest("lososd is told who may see the document, and opens nothing itself"):
    # From here on neither file can be opened from lososd's unit.
    box.succeed("systemctl restart lososd.service")
    box.wait_for_open_port(8082)
    pid = box.succeed("systemctl show -P MainPID lososd.service").strip()
    for file in TABLES:
        box.fail(f"nsenter -t {pid} -m test -s {file}")
    password = "Correct-Horse-Battery-9"
    claimed = json.loads(box.succeed(
        f"curl -sSf -H 'Content-Type: application/json' {API}/api/setup/claim "
        + "-d " + shlex.quote(json.dumps({"name": "juraj", "password": password}))
    ))
    token = claimed["token"]
    box.wait_until_succeeds(
        f"curl -sf -H 'Authorization: Bearer {token}' -H 'X-Losos-As: juraj' {API}/api/chat"
        " | grep -q '\"available\":true'",
        timeout=1200,
    )
    lososd(token, "juraj", "/api/people", {"name": "eva", "displayName": "Eva", "password": password, "groups": []})
    # Eva has it only through the accepted share in mesh.db.
    room = lososd(token, "eva", "/api/chat/office-room", {"fileId": 41})
    assert room["name"] == "Booth plan.md", room
    all_owned_by_the_service()
    asked = box.succeed("systemctl show -P NAccepted losos-cloud-viewers.socket")
    assert int(asked) > 0, asked
    # Only root may ask.
    socket = "/run/losos-cloud-viewers/ask.sock"
    box.succeed(f"test -S {socket}")
    for person in ("notshared", "nginx"):
        box.fail(f"runuser -u {person} -- test -w {socket}")
    box.succeed(dav(f"-T /etc/hostname '{DAV}/after.txt'"))

with subtest("a power cut in the middle of uploads damages nothing"):
    box.succeed(
        "systemd-run --unit=uploads bash -c "
        + shlex.quote("PATH=/run/current-system/sw/bin; i=0; while " + dav(f"-T /etc/hostname {DAV}/up-$((i++)).txt") + "; do :; done")
    )
    box.wait_until_succeeds(dav(f"{DAV}/up-20.txt"))
    box.succeed("sync")
    box.crash()
    boot(box)
    box.succeed("systemctl start losos-cloud.service")
    ready()
    for name in ("cloud.db", ".mesh/mesh.db"):
        assert tables(name, "PRAGMA integrity_check") == "ok", name
    for path in ("Booth%20plan.md", "after.txt", "up-20.txt"):
        box.succeed(dav(f"{DAV}/{path}"))
    box.succeed(dav(f"-T /etc/hostname '{DAV}/after-the-cut.txt'"))
    # The older build's own files are still there, untouched.
    kept = f"sqlite3 -readonly {TABLES[0]}.before-turso 'PRAGMA integrity_check'"
    assert box.succeed(kept).strip() == "ok"
