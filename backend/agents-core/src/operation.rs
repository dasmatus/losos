//! The GraphQL field a tool is called as. `losos-graph` reads these out of
//! the box's schema, which needs std, so lososd hands them in.

use alloc::string::String;

use serde_json::Value;

/// One root field of the box's GraphQL API, ready to be asked.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, new, build, take(document))]
pub struct Operation {
    /// Whether it is a field of `Query`.
    reads: bool,
    /// The document; its variables are the field's arguments by name.
    document: String,
    /// The JSON schema of the variables.
    arguments: Value,
}
