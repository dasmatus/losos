-- What `.dump` says of cloud.db from a build that kept it with SQLite: files and people.
BEGIN TRANSACTION;
CREATE TABLE app_passwords (
  id        INTEGER PRIMARY KEY AUTOINCREMENT,
  login     TEXT    NOT NULL,
  name      TEXT    NOT NULL,
  hash      TEXT    NOT NULL UNIQUE,
  created   INTEGER NOT NULL,
  last_used INTEGER NOT NULL
);
INSERT INTO "app_passwords" VALUES(1,'notshared','Laptop','0b7c9a539e310c59a58ee8aa818d7a39040e4e2de784b197323f41df38f96830',1798115465,1798115465);
CREATE TABLE favorites (
  owner TEXT    NOT NULL,
  file  INTEGER NOT NULL,
  PRIMARY KEY (owner, file)
);
CREATE TABLE files (
  id       INTEGER PRIMARY KEY AUTOINCREMENT,
  owner    TEXT    NOT NULL,
  path     TEXT    NOT NULL,
  parent   INTEGER,
  name     TEXT    NOT NULL,
  dir      INTEGER NOT NULL,
  size     INTEGER NOT NULL,
  mtime    INTEGER NOT NULL,
  etag     TEXT    NOT NULL,
  mime     TEXT    NOT NULL,
  checksum TEXT,
  created  INTEGER NOT NULL,
  UNIQUE (owner, path)
);
INSERT INTO "files" VALUES(1,'notshared','',NULL,'',1,16,1798115465,'663606194f3e0','httpd/unix-directory',NULL,1798115465);
INSERT INTO "files" VALUES(41,'notshared','Booth plan.md',1,'Booth plan.md',0,13,1798115465,'663606194a48a','text/markdown',NULL,1798115465);
CREATE TABLE knowledge_bases (
  id        INTEGER PRIMARY KEY AUTOINCREMENT,
  owner     TEXT    NOT NULL,
  folder_id INTEGER NOT NULL UNIQUE,
  slug      TEXT    NOT NULL UNIQUE,
  title     TEXT    NOT NULL,
  audience  TEXT    NOT NULL,
  created   INTEGER NOT NULL
);
CREATE TABLE login_flows (
  poll_hash    TEXT    PRIMARY KEY,
  login_token  TEXT    NOT NULL UNIQUE,
  client       TEXT    NOT NULL,
  created      INTEGER NOT NULL,
  login        TEXT,
  app_password TEXT
);
CREATE TABLE meta (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
INSERT INTO "meta" VALUES('instance','ocoldbuild01');
CREATE TABLE people (
  login TEXT PRIMARY KEY,
  name  TEXT NOT NULL,
  email TEXT NOT NULL,
  seen  INTEGER NOT NULL
);
CREATE TABLE props (
  file  INTEGER NOT NULL,
  ns    TEXT    NOT NULL,
  name  TEXT    NOT NULL,
  value TEXT    NOT NULL,
  PRIMARY KEY (file, ns, name)
);
CREATE TABLE shares (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  owner         TEXT    NOT NULL,
  file_id       INTEGER NOT NULL,
  kind          TEXT    NOT NULL,
  recipient     TEXT,
  perm          TEXT    NOT NULL,
  token         TEXT    UNIQUE,
  password_hash TEXT,
  expires       INTEGER,
  note          TEXT    NOT NULL DEFAULT '',
  created       INTEGER NOT NULL
);
CREATE TABLE trash (
  id       INTEGER PRIMARY KEY AUTOINCREMENT,
  owner    TEXT    NOT NULL,
  original TEXT    NOT NULL,
  name     TEXT    NOT NULL,
  dir      INTEGER NOT NULL,
  size     INTEGER NOT NULL,
  deleted  INTEGER NOT NULL,
  stored   TEXT    NOT NULL UNIQUE
);
INSERT INTO "trash" VALUES(1,'notshared','Old banner.md','Old banner.md',0,4,4102444800,'Old banner.md.d4102444800');
CREATE INDEX files_parent ON files (parent);
CREATE INDEX trash_owner ON trash (owner);
CREATE INDEX app_passwords_login ON app_passwords (login);
CREATE INDEX shares_owner ON shares (owner);
CREATE INDEX shares_recipient ON shares (recipient);
CREATE INDEX shares_file ON shares (file_id);
CREATE INDEX knowledge_bases_owner ON knowledge_bases (owner);
DELETE FROM "sqlite_sequence";
INSERT INTO "sqlite_sequence" VALUES('files',41);
INSERT INTO "sqlite_sequence" VALUES('app_passwords',1);
INSERT INTO "sqlite_sequence" VALUES('trash',1);
COMMIT;
