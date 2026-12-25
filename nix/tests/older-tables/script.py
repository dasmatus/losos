import json
import shlex

FORUM = "/var/lib/losos-forum/forum.sqlite"
CI = "/var/lib/losos-ci/ci.db"
SERVICES = {FORUM: "losos-forum", CI: "losos-ci"}
MATUS = "-H 'X-Losos-Forum-User: matus' -H 'X-Losos-Forum-Groups: losos-admins'"


def forum(args):
    """One call to the Forum's socket as nginx makes it, for matus."""
    return f"curl -sSf --unix-socket /run/losos-forum/http.sock {MATUS} {args}"


def mesh_ci(path):
    """One call to Mesh CI as lososd passes it on, for an administrator."""
    call = f"curl -sSf --unix-socket /run/losos-ci/api.sock -H 'X-Losos-Admin: 1' http://ci{path}"
    return json.loads(box.succeed(call))


def reply(text):
    """A post through GraphQL. A refusal is HTTP 200 too, so look for its id."""
    write = "mutation($input: ReplyInput!) { reply(id: 41, input: $input) { id } }"
    asked = {"query": write, "variables": {"input": {"body": text}}}
    kind = f"-H 'Content-Type: application/json' -d {shlex.quote(json.dumps(asked))}"
    return forum(f"{kind} http://forum/api/forum/graphql") + " | grep -q '\"reply\":{\"id\"'"


def ask(file, question):
    """SQLite's answer from a copy: the live file is another engine's."""
    box.succeed(f"rm -f /tmp/copy && losos-copy-db {file} /tmp/copy")
    assert box.succeed("sqlite3 /tmp/copy 'PRAGMA integrity_check'").strip() == "ok", file
    return box.succeed(f"sqlite3 /tmp/copy {shlex.quote(question)}").strip()


def start():
    box.succeed("mkdir -p /run/losos-test-gate")
    box.succeed(
        "printf 'LOSOS_EDGE_PATH_URL=https://edge.test\\nLOSOS_EDGE_PATH_TIER=tertiary\\n'"
        " > /run/losos-test-gate/edge-path.env"
    )
    box.succeed("systemctl start losos-forum.service losos-ci.service")
    box.wait_until_succeeds(forum("http://forum/health"), timeout=300)
    box.wait_until_succeeds("curl -sSf --unix-socket /run/losos-ci/api.sock http://ci/ci", timeout=300)


def owned_by_their_services():
    for file, user in SERVICES.items():
        strangers = box.succeed(f"find $(dirname {file}) ! -user {user}").split()
        assert strangers == [], strangers


def old_rows_are_there():
    page = box.succeed(forum("http://forum/forum/t/41"))
    assert "Printer on the LAN" in page and "Yes, in the hall." in page, page[:3000]
    assert "First post." in box.succeed(forum("http://forum/blog/matus/hello"))
    run = json.dumps(mesh_ci("/ci/runs/31"))
    assert "Pack the ISO" in run and "x86_64" in run, run


boot(box)
box.wait_for_unit("multi-user.target")

with subtest("the files an older build left, their last rows still in the log"):
    for file, script in ((FORUM, OLD_FORUM), (CI, OLD_CI)):
        user = SERVICES[file]
        box.succeed(
            f"install -d -m 0700 -o {user} -g {user} $(dirname {file})",
            f"runuser -u {user} -- leave-older-tables {file} {script}",
            f"test -s {file}-wal",
        )

with subtest("both services take them over at their first start"):
    start()
    for file, service in SERVICES.items():
        box.succeed(f"systemctl show -P NRestarts {service}.service | grep -x 0")
        box.succeed(f"test -s {file}.before-turso && test -s {file}.turso")
    owned_by_their_services()
    old_rows_are_there()
    assert ask(FORUM, "SELECT private_pem FROM people WHERE name = 'matus'") == "the private key"
    assert ask(FORUM, "SELECT count(*) FROM followers") == "1"
    assert ask(CI, "SELECT value FROM settings WHERE key = 'lend'") == "never"

with subtest("the Forum writes on, and is copied meanwhile"):
    loop = f"PATH=/run/current-system/sw/bin; while {reply('again')}; do :; done"
    box.succeed(f"systemd-run --unit=replies bash -c {shlex.quote(loop)}")
    seen = 0
    for _ in range(4):
        box.wait_until_succeeds(forum("http://forum/health"))
        box.sleep(2)
        count = int(ask(FORUM, "SELECT count(*) FROM posts WHERE topic_id = 41"))
        assert count > seen, (count, seen)
        seen = count
    box.succeed("systemctl is-active replies.service")
    owned_by_their_services()

with subtest("a power cut in the middle of the writes damages nothing"):
    box.succeed("sync")
    box.crash()
    boot(box)
    # The files as the cut left them, their logs beside them: a copy made by
    # losos-copy-db would not show what the engine itself reads.
    for file in SERVICES:
        box.succeed(f"cp {file} /tmp/cut", f"cp {file}-wal /tmp/cut-wal")
        assert box.succeed("sqlite3 /tmp/cut 'PRAGMA integrity_check'").strip() == "ok", file
        box.succeed("rm -f /tmp/cut*")
    start()
    old_rows_are_there()
    assert int(ask(FORUM, "SELECT count(*) FROM posts WHERE topic_id = 41")) >= seen
    assert ask(CI, "SELECT number FROM runs WHERE id = 31") == "7"
    box.succeed(reply("after the cut"))

with subtest("a copy goes back in, as a restore puts it"):
    box.succeed(f"losos-copy-db {FORUM} /tmp/backup")
    box.succeed(reply("after the backup"))
    assert ask(FORUM, "SELECT count(*) FROM posts WHERE body = 'after the backup'") == "1"
    box.succeed(
        "systemctl stop losos-forum.service",
        f"rm -f {FORUM} {FORUM}-wal {FORUM}-shm {FORUM}-tshm {FORUM}.turso",
        f"install -m 0600 -o losos-forum -g losos-forum /tmp/backup {FORUM}",
    )
    start()
    old_rows_are_there()
    assert ask(FORUM, "SELECT count(*) FROM posts WHERE body = 'after the cut'") == "1"
    assert ask(FORUM, "SELECT count(*) FROM posts WHERE body = 'after the backup'") == "0"
    # The file the older build left is still its own, and whole.
    box.succeed(f"cp {FORUM}.before-turso /tmp/older && cp {FORUM}.before-turso-wal /tmp/older-wal")
    assert box.succeed("sqlite3 /tmp/older 'SELECT count(*) FROM posts'").strip() == "3"
