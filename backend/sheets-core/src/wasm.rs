//! The browser's half of the formula engine. Strings in, JSON text out —
//! the same contract as losos-mdx's `wasm.rs`, which the page loads beside
//! this module. Nothing here touches the network or the DOM.

use wasm_bindgen::prelude::*;

fn js(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

/// The SQL expression the box would run for this formula over `table`, for
/// the query view's preview and for the formula inspector.
///
/// # Errors
/// As [`crate::to_sql`].
#[wasm_bindgen(js_name = toSql)]
pub fn to_sql_js(source: &str, table: &str) -> Result<String, JsError> {
    crate::to_sql(source, table).map_err(js)
}

/// Evaluates a formula against one row (JSON object) and the rest of the
/// sheet (JSON array), returning the JSON value as text. The CSR grid uses
/// this for the optimistic value shown while a cell edit goes to the box.
/// # Errors
/// As [`crate::evaluate`].
#[wasm_bindgen]
pub fn evaluate(source: &str, row: &str, table: &str) -> Result<String, JsError> {
    crate::evaluate(source, row, table).map_err(js)
}

/// The parsed tree as JSON. The formula editor uses it to warn about a
/// function or reference it cannot use before sending anything to the box.
///
/// # Errors
/// As [`crate::tree_json`].
#[wasm_bindgen(js_name = parseFormula)]
pub fn parse_formula(source: &str) -> Result<String, JsError> {
    crate::tree_json(source).map_err(js)
}
