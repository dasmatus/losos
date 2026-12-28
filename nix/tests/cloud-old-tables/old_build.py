"""Fill a file of tables from SQL and stop without closing it, as a build
of LosOS Cloud that used SQLite did when the box lost power."""
import os
import sqlite3
import sys

path, *scripts = sys.argv[1:]
tables = sqlite3.connect(path, isolation_level=None)
tables.execute("PRAGMA journal_mode = WAL")
tables.execute("PRAGMA wal_autocheckpoint = 0")
for script in scripts:
    with open(script) as sql:
        tables.executescript(sql.read())
os._exit(0)
