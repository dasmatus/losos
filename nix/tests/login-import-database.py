# Write Authelia's database at argv[1] with argv[2]'s authenticator app, whose
# secret is argv[3], sealed under the key on stdin as its schema 24 did.
import hashlib
import os
import sqlite3
import sys

from cryptography.hazmat.primitives.ciphers.aead import AESGCM

path, name, secret = sys.argv[1:]
key = AESGCM(hashlib.sha256(sys.stdin.read().strip().encode()).digest())


def seal(value):
    nonce = os.urandom(12)
    return nonce + key.encrypt(nonce, value.encode(), None)


db = sqlite3.connect(path)
db.executescript(
    """
    CREATE TABLE migrations (id INTEGER PRIMARY KEY, version_after INTEGER);
    CREATE TABLE encryption (id INTEGER PRIMARY KEY, name TEXT, value BLOB);
    CREATE TABLE totp_configurations (id INTEGER PRIMARY KEY, username TEXT,
      algorithm TEXT, digits INTEGER, period INTEGER, secret BLOB);
    CREATE TABLE webauthn_credentials (id INTEGER PRIMARY KEY, rpid TEXT, username TEXT,
      description TEXT, kid TEXT, public_key BLOB, sign_count INTEGER, legacy BOOLEAN,
      created_at DATETIME, last_used_at DATETIME);
    CREATE TABLE webauthn_users (id INTEGER PRIMARY KEY, rpid TEXT, username TEXT, userid TEXT);
    INSERT INTO migrations (version_after) VALUES (24);
    """
)
db.execute("INSERT INTO encryption (name, value) VALUES ('check', ?)", [seal("a check value")])
db.execute(
    "INSERT INTO totp_configurations (username, algorithm, digits, period, secret)"
    " VALUES (?, 'SHA1', 6, 30, ?)",
    [name, seal(secret)],
)
db.commit()
