//! The trades this box is a side of.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

/// What the box knows of its own trades, from `/market/account`.
#[derive(Debug, Default, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Mine {
    purchases: Vec<String>,
    sales: Vec<String>,
}

impl Mine {
    /// The order ids of the account view's `purchases` and `sales`.
    #[must_use]
    pub fn from_account(account: &Value) -> Self {
        let ids = |key: &str| {
            account[key].as_array().map_or_default(|a| {
                a.iter()
                    .filter_map(|o| o["id"].as_str().map(str::to_string))
                    .collect()
            })
        };
        Self {
            purchases: ids("purchases"),
            sales: ids("sales"),
        }
    }
}
