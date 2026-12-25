//! The messages the server sends.

use serde_json::{json, Value};

/// Why a request gets no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotJson,
    Invalid,
    UnknownMethod,
    WrongParams,
    NotInitialized,
}

impl Refusal {
    fn code(self) -> i32 {
        match self {
            Refusal::NotJson => -32700,
            Refusal::Invalid => -32600,
            Refusal::UnknownMethod => -32601,
            Refusal::WrongParams => -32602,
            Refusal::NotInitialized => -32002,
        }
    }

    fn says(self) -> &'static str {
        match self {
            Refusal::NotJson => "the message is not JSON",
            Refusal::Invalid => "the message is not a request this server can take now",
            Refusal::UnknownMethod => "this server does not have that method",
            Refusal::WrongParams => "the parameters do not name a place in an open document",
            Refusal::NotInitialized => "the first request has to be initialize",
        }
    }
}

/// Puts what the server says into JSON-RPC.
#[derive(Debug, Clone, Copy)]
pub struct Message;

impl Message {
    pub(crate) fn answer(id: &Value, result: &Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "result": result })
    }

    #[must_use]
    pub fn refusal(id: &Value, refusal: Refusal) -> Value {
        let error = json!({ "code": refusal.code(), "message": refusal.says() });
        json!({ "jsonrpc": "2.0", "id": id, "error": error })
    }

    pub(crate) fn notice(method: &str, params: &Value) -> Value {
        json!({ "jsonrpc": "2.0", "method": method, "params": params })
    }
}
