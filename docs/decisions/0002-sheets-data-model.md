# 0002 · LosOS Sheets keeps one file for the grid, the SQL view and the document

Status: accepted

## Context

LosOS Sheets is meant to remove the line between a spreadsheet and a
database: editing a cell is a database write, and a database change is
visible in the grid. It needs an MDX cell type, an Excel import path and a
single file an owner can move between boxes. The appliance builds offline
from one lockfile per crate, has little memory for builds, and treats every
document from outside as hostile.

The `libsql` and `turso` crates are in no lockfile and no local cargo cache
in this tree. Bundled `rusqlite` 0.42 already writes the SQLite file format
that libSQL opens, and is already built for the appliance. Adding a new
network database client would enlarge the closure and the build for no
local gain.

## Decision

- A workbook is one SQLite file. A sheet is a real table, a typed field is
  a real column and a row is a record. The grid and the read-only SQL view
  use the same connection state; names people type never become SQL
  identifiers.
- Formulas are a fixed grammar in `backend/sheets-core`, shared by the
  service and the browser's WebAssembly build. A formula translates to one
  SQL expression (or evaluates against a row of JSON in the browser); it is
  never executed as a script and no arbitrary SQL can be written into a
  cell.
- The native file is `.sheets`: a `tar.xz` with `manifest.json`,
  `workbook.db` and `document.mdx`. The MDX document holds cell sources by
  sheet, column and row. Import checks member names, paths, types, counts
  and sizes before use, and renders every MDX cell through `losos-mdx`'s
  sanitizer before writing anything.
- Excel import reads `.xlsx` with the existing `zip`/`quick-xml` crates and
  `.xls` with a small BIFF8/OLE2 reader in the same module. No external
  office program is started. A formula whose source the grammar cannot
  express is kept as text with a note; an `.xls` cached value is kept when
  its token stream cannot be read.
- The page is client-rendered React. Both Rust pieces it needs — the
  formula engine and `losos-mdx` — are WebAssembly packages built the way
  the Lab's crates are built, so the browser and the box use one sanitizer
  and one grammar.

## Consequences

- "Turso-based" here means the on-disk libSQL/SQLite format, not a Turso
  network client. A remote sync would be an additional transport beside
  this store, not a change to the file format.
- A new Rust crate (`backend/sheets-core`) joins `crates.json`, with its
  own lock and Nix wasm package. `losos-sheets` itself is a second binary
  of the existing `backend` crate, so the service ships with lososd and
  adds no second vendored dependency set.
- `.xls` formulas arrive as cached values. Owners who need the formulas
  translated save the file as `.xlsx` before importing.
- Every workbook write is a SQL statement with bound parameters; the
  limits on rows, fields, cell size and import size are part of the
  service's security surface and are asserted in tests.

## What would change it

A locally vendored `libsql` crate with a small build could replace
`rusqlite` without changing the file format. A second, distinct MDX
sanitizer in JavaScript would break the one-sanitizer promise and should
not be added.
