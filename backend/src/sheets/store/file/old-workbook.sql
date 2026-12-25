-- A workbook as LosOS Sheets kept it in SQLite.
PRAGMA journal_mode = WAL;
CREATE TABLE sheets_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE sheets_list (id TEXT PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE fields (
  id TEXT PRIMARY KEY, sheet TEXT NOT NULL, name TEXT NOT NULL,
  kind TEXT NOT NULL, position INTEGER NOT NULL, col TEXT NOT NULL);
CREATE TABLE mdx_docs (
  sheet TEXT NOT NULL, row INTEGER NOT NULL, col TEXT NOT NULL,
  source TEXT NOT NULL, PRIMARY KEY (sheet, row, col));
CREATE TABLE cell_styles (
  sheet TEXT NOT NULL, row INTEGER NOT NULL, field TEXT NOT NULL,
  style TEXT NOT NULL, PRIMARY KEY (sheet, row, field));
INSERT INTO sheets_meta VALUES ('name', 'Household budget');
CREATE TABLE "s_00000000000000bb" ("_row" INTEGER PRIMARY KEY);
INSERT INTO sheets_list VALUES ('00000000000000bb', 'Costs');
ALTER TABLE "s_00000000000000bb" ADD COLUMN "c0" TEXT;
ALTER TABLE "s_00000000000000bb" ADD COLUMN "c1" REAL;
ALTER TABLE "s_00000000000000bb" ADD COLUMN "c2" TEXT;
INSERT INTO fields VALUES
  ('0000000000000001', '00000000000000bb', 'Item', 'text', 0, 'c0'),
  ('0000000000000002', '00000000000000bb', 'Qty', 'number', 1, 'c1'),
  ('0000000000000003', '00000000000000bb', 'Sum', 'formula', 2, 'c2');
INSERT INTO "s_00000000000000bb" VALUES
  (1, 'Nájom 🏠', 2.0, '=Qty*12.5'), (2, 'It''s "quoted"', NULL, NULL);
INSERT INTO cell_styles VALUES
  ('00000000000000bb', 1, '0000000000000001', '{"bold":true}');
