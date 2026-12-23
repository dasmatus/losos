CHAT = "/home/notshared/data/chat/synapse"


def chat_sql(statement):
    return box.succeed(f"sqlite3 {CHAT}/homeserver.db {shlex.quote(statement)}").strip()


def chat_answers():
    box.wait_until_succeeds("curl -sf http://127.0.0.1:8008/_matrix/client/versions", timeout=900)


start_all()
with subtest("a first start that was cut short is made again"):
    box.wait_for_unit("losos-chat.service")
    box.succeed("systemctl stop losos-chat.service")
    # What a kill in the middle leaves: Synapse's tables, and no version yet.
    chat_sql("DELETE FROM schema_version")
    box.succeed("systemctl start losos-chat.service")
    chat_answers()
    assert chat_sql("SELECT count(*) FROM schema_version") == "1"
    box.succeed(f"test -s {CHAT}/homeserver.db.unfinished")

with subtest("a finished database is kept at every later start"):
    box.succeed(f"rm {CHAT}/homeserver.db.unfinished*")
    chat_sql("CREATE TABLE losos_test_mark (kept)")
    box.succeed("systemctl restart losos-chat.service")
    chat_answers()
    chat_sql("SELECT * FROM losos_test_mark")
    chat_sql("DROP TABLE losos_test_mark")
    box.fail(f"test -e {CHAT}/homeserver.db.unfinished")
