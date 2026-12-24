//! GitHub Actions' expression language, `losos_ci_core::expr`, by the names
//! the service calls it.

use losos_ci_core::expr::Loose;
use serde_json::Value;

/// GitHub's truthiness.
pub(crate) fn truthy(value: &Value) -> bool {
    Loose::truthy(value)
}
