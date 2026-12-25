//! What Docker sends with a call to its volume plugin.

use alloc::collections::BTreeMap;
use alloc::string::String;

use serde::Deserialize;

/// One call; each kind fills in what it needs.
#[derive(Debug, Default, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(rename_all = "PascalCase", default)]
pub struct Call {
    name: String,
    opts: Option<BTreeMap<String, String>>,
    #[serde(rename = "ID")]
    id: String,
}

impl Call {
    /// Docker sends some calls with no body, or with `null`.
    #[must_use]
    pub fn read(body: &[u8]) -> Self {
        let given = serde_json::from_slice::<Option<Self>>(body);
        given.ok().flatten().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
