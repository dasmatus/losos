-- What `.dump` says of .mesh/mesh.db from a build that kept it with SQLite.
BEGIN TRANSACTION;
CREATE TABLE incoming_mesh (
  id TEXT NOT NULL,
  remote TEXT NOT NULL,
  owner_remote TEXT NOT NULL,
  owner_name TEXT NOT NULL,
  recipient TEXT NOT NULL,
  name TEXT NOT NULL,
  folder INTEGER NOT NULL,
  size INTEGER NOT NULL,
  perm TEXT NOT NULL,
  state TEXT NOT NULL,
  created INTEGER NOT NULL,
  unsynced INTEGER NOT NULL DEFAULT 0,
  file_id INTEGER NOT NULL,
  PRIMARY KEY (remote, id)
);
CREATE TABLE outgoing (
  id TEXT PRIMARY KEY,
  owner TEXT NOT NULL,
  owner_address TEXT NOT NULL,
  owner_name TEXT NOT NULL,
  file_id INTEGER NOT NULL,
  name TEXT NOT NULL,
  folder INTEGER NOT NULL,
  recipient TEXT NOT NULL,
  remote TEXT NOT NULL,
  perm TEXT NOT NULL,
  state TEXT NOT NULL,
  created INTEGER NOT NULL
);
INSERT INTO "outgoing" VALUES('oldshare01','notshared','notshared@mattbox.local','Matt',41,'Booth plan.md',0,'eva@mattbox.local','mattbox.local','edit','accepted',1790000000);
CREATE TABLE pins (
  name TEXT PRIMARY KEY,
  key TEXT NOT NULL,
  seen INTEGER NOT NULL
);
INSERT INTO "pins" VALUES('labbox.local','old-key',1790000000);
CREATE INDEX outgoing_remote ON outgoing (remote);
COMMIT;
