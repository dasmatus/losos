-- What `.dump` says of cloud.db from a build that kept it with SQLite: boards, calendars and photos.
BEGIN TRANSACTION;
CREATE TABLE board (
    id        INTEGER PRIMARY KEY,
    title     TEXT NOT NULL,
    color     TEXT,
    owner     TEXT NOT NULL,
    repo      TEXT,
    archived  INTEGER NOT NULL DEFAULT 0,
    created   INTEGER NOT NULL,
    updated   INTEGER NOT NULL
);
CREATE TABLE board_column (
    id        INTEGER PRIMARY KEY,
    board_id  INTEGER NOT NULL REFERENCES board (id) ON DELETE CASCADE,
    title     TEXT NOT NULL,
    position  INTEGER NOT NULL,
    state     TEXT CHECK (state IN ('open', 'closed'))
);
CREATE TABLE board_label (
    id        INTEGER PRIMARY KEY,
    board_id  INTEGER NOT NULL REFERENCES board (id) ON DELETE CASCADE,
    name      TEXT NOT NULL,
    color     TEXT
);
CREATE TABLE board_member (
    board_id   INTEGER NOT NULL REFERENCES board (id) ON DELETE CASCADE,
    login      TEXT NOT NULL,
    can_edit   INTEGER NOT NULL DEFAULT 0,
    can_share  INTEGER NOT NULL DEFAULT 0,
    can_manage INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (board_id, login)
);
CREATE TABLE calendar_feed (
    collection    INTEGER PRIMARY KEY REFERENCES dav_collection (id) ON DELETE CASCADE,
    url           TEXT NOT NULL,
    refresh       INTEGER NOT NULL,
    fetched       INTEGER,
    ok            INTEGER,
    error         TEXT NOT NULL DEFAULT '',
    etag          TEXT NOT NULL DEFAULT '',
    last_modified TEXT NOT NULL DEFAULT ''
);
CREATE TABLE calendar_publish (
    collection INTEGER PRIMARY KEY REFERENCES dav_collection (id) ON DELETE CASCADE,
    token      TEXT NOT NULL UNIQUE,
    created    INTEGER NOT NULL
);
CREATE TABLE card (
    id          INTEGER PRIMARY KEY,
    board_id    INTEGER NOT NULL REFERENCES board (id) ON DELETE CASCADE,
    column_id   INTEGER NOT NULL REFERENCES board_column (id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    title       TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    due         INTEGER,
    link_repo   TEXT,
    link_number INTEGER,
    archived    INTEGER NOT NULL DEFAULT 0,
    created     INTEGER NOT NULL,
    updated     INTEGER NOT NULL,
    done_at     INTEGER
);
CREATE TABLE card_assignee (
    card_id   INTEGER NOT NULL REFERENCES card (id) ON DELETE CASCADE,
    login     TEXT NOT NULL,
    PRIMARY KEY (card_id, login)
);
CREATE TABLE card_comment (
    id        INTEGER PRIMARY KEY,
    card_id   INTEGER NOT NULL REFERENCES card (id) ON DELETE CASCADE,
    author    TEXT NOT NULL,
    body      TEXT NOT NULL,
    created   INTEGER NOT NULL
);
CREATE TABLE card_label (
    card_id   INTEGER NOT NULL REFERENCES card (id) ON DELETE CASCADE,
    label_id  INTEGER NOT NULL REFERENCES board_label (id) ON DELETE CASCADE,
    PRIMARY KEY (card_id, label_id)
);
CREATE TABLE dav_change (
    collection  INTEGER NOT NULL REFERENCES dav_collection (id) ON DELETE CASCADE,
    sync        INTEGER NOT NULL,
    uri         TEXT NOT NULL,
    deleted     INTEGER NOT NULL,
    PRIMARY KEY (collection, sync, uri)
);
INSERT INTO "dav_change" VALUES(3,2,'booth-1.ics',0);
CREATE TABLE dav_collection (
    id          INTEGER PRIMARY KEY,
    owner       TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('calendar', 'addressbook')),
    uri         TEXT NOT NULL,
    name        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    color       TEXT,
    components  TEXT NOT NULL DEFAULT 'VEVENT,VTODO',
    timezone    TEXT,
    position    INTEGER NOT NULL DEFAULT 0,
    sync        INTEGER NOT NULL DEFAULT 1,
    created     INTEGER NOT NULL,
    UNIQUE (owner, kind, uri)
);
INSERT INTO "dav_collection" VALUES(1,'notshared','calendar','personal','Personal','','#0082C9','VEVENT,VTODO',NULL,0,1,1798115465);
INSERT INTO "dav_collection" VALUES(2,'notshared','addressbook','contacts','Contacts','',NULL,'VEVENT,VTODO',NULL,0,1,1798115465);
INSERT INTO "dav_collection" VALUES(3,'notshared','calendar','market','market','',NULL,'VEVENT,VTODO',NULL,0,2,1798115465);
CREATE TABLE dav_object (
    id          INTEGER PRIMARY KEY,
    collection  INTEGER NOT NULL REFERENCES dav_collection (id) ON DELETE CASCADE,
    uri         TEXT NOT NULL,
    data        TEXT NOT NULL,
    etag        TEXT NOT NULL,
    component   TEXT,
    uid         TEXT,
    first       INTEGER,
    last        INTEGER,
    modified    INTEGER NOT NULL,
    UNIQUE (collection, uri)
);
INSERT INTO "dav_object" VALUES(1,3,'booth-1.ics','BEGIN:VCALENDAR
VERSION:2.0
PRODID:-//test//EN
BEGIN:VEVENT
UID:booth-1
DTSTAMP:20260901T080000Z
DTSTART:20260912T080000Z
DTEND:20260912T150000Z
SUMMARY:Farmers market
END:VEVENT
END:VCALENDAR
','"c69519903639400590e327726adf5620147c098f"','VEVENT','booth-1',1789200000,1789225200,1798115465);
CREATE TABLE photo_faces (
  id        INTEGER PRIMARY KEY AUTOINCREMENT,
  owner     TEXT    NOT NULL,
  file_id   INTEGER NOT NULL,
  -- Left, top, width and height as fractions of the upright picture.
  x REAL NOT NULL, y REAL NOT NULL, w REAL NOT NULL, h REAL NOT NULL,
  score     REAL    NOT NULL,
  embedding BLOB    NOT NULL,
  person    INTEGER
);
CREATE TABLE photo_meta (
  file_id INTEGER PRIMARY KEY,
  owner   TEXT    NOT NULL,
  etag    TEXT    NOT NULL,
  taken   TEXT,
  camera  TEXT,
  summary TEXT    NOT NULL,
  fields  TEXT    NOT NULL,
  -- Whether the faces of this content have been looked for.
  faces   INTEGER NOT NULL DEFAULT 0,
  -- The file would not open as a picture; tried again when it changes.
  broken  INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE photo_people (
  id       INTEGER PRIMARY KEY AUTOINCREMENT,
  owner    TEXT    NOT NULL,
  name     TEXT    NOT NULL DEFAULT '',
  centroid BLOB    NOT NULL
);
CREATE INDEX photo_meta_owner ON photo_meta (owner);
CREATE INDEX photo_people_owner ON photo_people (owner);
CREATE INDEX photo_faces_owner ON photo_faces (owner);
CREATE INDEX photo_faces_file ON photo_faces (file_id);
CREATE INDEX photo_faces_person ON photo_faces (person);
CREATE INDEX dav_object_uid ON dav_object (collection, uid);
INSERT INTO board VALUES(1,'Farmers market','31cc7c','notshared',NULL,0,1798115465,1798115465);
INSERT INTO board_column VALUES(1,1,'To do',0,NULL),(2,1,'Done',1,'closed');
INSERT INTO card VALUES(1,1,1,0,'Print the booth banner','',NULL,NULL,NULL,0,1798115465,1798115465,NULL);
COMMIT;
