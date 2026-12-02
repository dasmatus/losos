//! LosOS Sheets: a spreadsheet whose cells are rows in a real SQLite /
//! libSQL table. The grid and the SQL view read the same file; an edit is a
//! parameterized statement against that file, and a query is a read-only
//! statement against it. A `.sheets` file is this database plus its MDX
//! document in a tar.xz, so a workbook travels as one file.
//!
//! The name "Turso" is a claim about the format, not a runtime dependency:
//! libSQL opens the same SQLite file format the bundled SQLite driver here
//! writes, and the store keeps to the portable subset. No network client is
//! needed for the appliance's local workbooks.

pub mod archive;
pub mod excel;
pub mod export;
pub mod server;
pub mod store;

pub use archive::{export_workbook, import_sheets, render_mdx};
pub use excel::{import_excel, ImportNote};
pub use store::{Cell, Field, FieldKind, Sheet, Store, Workbook};
