//! Reading what the page sends.

use crate::fail::Fail;
use alloc::{format, string::String, vec::Vec};
use serde_json::{Map, Value};

pub(crate) struct Input;

impl Input {
    pub(crate) fn object(text: &str) -> Result<Map<String, Value>, Fail> {
        serde_json::from_str(text).map_err(|_| Fail::NotReadable)
    }
    pub(crate) fn ids(text: &str) -> Result<Vec<String>, Fail> {
        serde_json::from_str(text).map_err(|_| Fail::NotReadable)
    }
    /// A drag's gesture number, as JavaScript sends it.
    pub(crate) fn gesture(g: f64) -> u64 {
        // Whole numbers below 2^53 from a counter; anything else is gesture 0.
        format!("{:.0}", g.max(0.0)).parse().unwrap_or(0)
    }
    pub(crate) fn rect(text: &str) -> Result<[f64; 4], Fail> {
        let o = Input::object(text)?;
        let num = |k: &str| o.get(k).and_then(Value::as_f64).ok_or(Fail::NeedsSize);
        Ok([num("x")?, num("y")?, num("width")?, num("height")?])
    }
}
