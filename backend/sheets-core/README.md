# losos-sheets-core

The formula language of LosOS Sheets, written once and compiled twice:
natively into `losos-sheets` (the `backend` crate) and to WebAssembly for
the client-rendered page (`losos-admin-ui`). Being a crate of its own keeps
the wasm build small: it has no SQLite or HTTP dependency.

## Contract

Strings in, JSON out. Inputs are optional, so a cell someone typed by hand
cannot inject a statement:

- `to_sql(source, table)` returns one SQL expression over a sheet's generated
  table name. Identifiers are validated and quoted, strings are escaped,
  numbers must be finite, and only the functions below exist. It is used to
  check a formula before it is stored and to show its SQL in the query view.
- `evaluate(source, row, table)` evaluates the same expression against a JSON
  row and a JSON array of rows, returning a JSON value as text. The browser
  uses it for the value shown while an edit goes to the box; the service uses
  it when it draws the grid.
- `tree_json(source)` is the parse tree for the editor.
- With the `wasm` feature, the same three functions are exported as
  `toSql`, `evaluate` and `parseFormula` (see `src/wasm.rs`). The wasm-bindgen
  version is pinned to the one in `backend/mdx`, so one CLI builds both.

## Grammar

`=Qty*2`, `=SUM(Subtotal2:Subtotal9)`, `=IF(Qty>10;"many";"few")`,
`=ROUND(Avg*100)/100`. Operators: `+ - * / % ^ &`, `= <> < <= > >=`, `AND`,
`OR` and unary `-`, `+`, `NOT`. Functions: `SUM`, `AVG`/`AVERAGE`, `MIN`,
`MAX`, `COUNT`, `ABS`, `ROUND`, `POWER`, `LEN`/`LENGTH`, `UPPER`, `LOWER`,
`COALESCE` and `IF`. A range is only legal as an aggregate's argument. Cell
references (`B2`) read that row of the same sheet; a bare name (`Qty`) reads
the current row; both the human field name and the generated column letter
are available to the evaluator.
Formulas nest at most 64 levels and have at most 256 operations; larger formulas are rejected.

A formula is not a statement. There is no way to write SQL, JavaScript, a
file path or a network call through it. The wasm build has no DOM, no
network and no filesystem.

## Build and test

```sh
cargo test --manifest-path backend/sheets-core/Cargo.toml
cargo clippy --manifest-path backend/sheets-core/Cargo.toml --all-targets -- -D warnings
bun run sheets         # in admin-ui/app: wasm-bindgen package into src/sheets/pkg
```

The Nix package `losos-sheets-wasm` is the same crate with `--features wasm`,
built by `labWasm` in `nix/packages.nix`. `nix build
.#checks.x86_64-linux.losos-sheets-wasm` loads both this package and
`losos-mdx-wasm` the way the page does and checks their answers.
