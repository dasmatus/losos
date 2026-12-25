//! What the editor said it can show.

use serde_json::Value;

/// Read once, from the editor's `initialize`.
#[derive(Debug, Clone, Copy, Default, losos_fields::Fields)]
#[fields(copy)]
pub(crate) struct Wishes {
    /// Text with places to fill in, moved between with Tab.
    snippets: bool,
}

impl Wishes {
    pub(crate) fn read(params: &Value) -> Wishes {
        let snippets = params
            .pointer("/capabilities/textDocument/completion/completionItem/snippetSupport")
            .and_then(Value::as_bool);
        Wishes {
            snippets: snippets.unwrap_or(false),
        }
    }
}
