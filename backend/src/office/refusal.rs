//! What a refused import tells the page.

use super::import::ImportError;
use serde_json::{json, Value};

impl ImportError {
    /// The JSON body. An unsupported format is named apart from the
    /// sentence, so the page can say it in the person's language.
    pub(crate) fn answer(&self) -> Value {
        let error = self.to_string();
        match self {
            ImportError::Unsupported(extension) => {
                json!({ "error": error, "extension": extension })
            }
            _ => json!({ "error": error }),
        }
    }
}

#[cfg(test)]
mod tests;
