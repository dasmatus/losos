# The end of nix/tests/chat.nix: a homeserver from before chat was the
# owner's own is moved once and never written over. The helpers are that
# file's.

with subtest("a homeserver an older box kept in the shared domain moves to the owner's folder"):
    before = rooms(juraj, session(juraj)["accessToken"])
    box.succeed("systemctl stop losos-chat.service")
    # What an older box looks like: Synapse's folder in the shared
    # user's domain, the owner's folder empty.
    box.succeed("install -d -m 0700 -o shared -g shared /home/shared/data/chat")
    box.succeed("mv /home/notshared/data/chat/synapse /home/shared/data/chat/synapse")
    box.succeed("chown -R shared:shared /home/shared/data/chat")
    box.succeed("systemctl restart losos-chat-setup.service")
    box.succeed("systemctl start losos-chat.service")
    box.wait_until_succeeds("curl -sf http://127.0.0.1:8008/_matrix/client/versions")
    box.succeed("test -s /home/notshared/data/chat/synapse/homeserver.db")
    box.fail("test -e /home/shared/data/chat/synapse")
    assert box.succeed("stat -c '%U' /home/notshared/data/chat/synapse/homeserver.db").strip() == "notshared"
    assert rooms(juraj, session(juraj)["accessToken"]) == before
    # A folder that is already there is never written over.
    box.succeed("systemctl stop losos-chat.service")
    box.succeed("install -d -m 0700 -o shared -g shared /home/shared/data/chat/synapse")
    box.succeed("echo old > /home/shared/data/chat/synapse/homeserver.db")
    box.succeed("systemctl restart losos-chat-setup.service")
    box.succeed("test -s /home/shared/data/chat/synapse/homeserver.db")
    box.succeed("test $(wc -c < /home/notshared/data/chat/synapse/homeserver.db) -gt 100000")
    box.succeed("systemctl start losos-chat.service")
    box.wait_until_succeeds("curl -sf http://127.0.0.1:8008/_matrix/client/versions")
