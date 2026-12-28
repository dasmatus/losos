//! A version someone pushed, read back from its files.

use super::{Kept, Meta, Version};
use alloc::{
    format,
    string::{String, ToString},
};

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Pushed {
    name: String,
    summary: Option<String>,
    prompt: Option<String>,
    source: String,
}

impl Pushed {
    /// Read it: `app.jsx` must be there; `losos-app.json`, when it is, must
    /// be what [`Version::files`] writes, and its name wins over the app's.
    ///
    /// # Errors
    /// What the version lacks, to go after "was not taken:".
    pub fn read(
        current: &Version,
        source: Option<String>,
        meta: Option<String>,
    ) -> Result<Self, String> {
        let Some(source) = source else {
            return Err(format!(
                "the pushed version has no {}",
                Kept::Source.as_str()
            ));
        };
        let Some(text) = meta else {
            return Ok(Self {
                name: current.name().to_string(),
                summary: current.summary().map(str::to_string),
                prompt: current.prompt().map(str::to_string),
                source,
            });
        };
        let meta: Meta = serde_json::from_str(&text).map_err(|error| {
            format!(
                "{} is not what the box writes ({error})",
                Kept::Meta.as_str()
            )
        })?;
        Ok(Self {
            name: meta.name().clone(),
            summary: meta.summary().clone(),
            prompt: meta.prompt().clone(),
            source,
        })
    }
}
