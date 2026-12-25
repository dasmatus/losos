"""Hold a file of tables open and write to it, as LosOS Cloud did in a build
that used SQLite, until it is stopped."""
import itertools
import sqlite3
import sys
import time

tables = sqlite3.connect(sys.argv[1], isolation_level=None)
for beat in itertools.count(1):
    tables.execute("INSERT OR REPLACE INTO meta VALUES ('beat', ?)", (beat,))
    time.sleep(0.1)
