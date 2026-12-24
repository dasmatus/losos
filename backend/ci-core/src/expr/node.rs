//! The tree an expression parses to.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// A parsed expression.
#[derive(Debug, Clone)]
pub(super) enum Node {
    Lit(Value),
    Context(String),
    Prop(Box<Node>, String),
    Index(Box<Node>, Box<Node>),
    Star(Box<Node>),
    Not(Box<Node>),
    Bin(&'static str, Box<Node>, Box<Node>),
    Call(String, Vec<Node>),
}

impl Node {
    /// Whether an expression calls one of the status functions, which decides
    /// whether `if:` gets GitHub's implicit `success() &&`.
    pub(super) fn uses_status(&self) -> bool {
        match self {
            Node::Call(name, args) => {
                matches!(
                    name.as_str(),
                    "success" | "failure" | "cancelled" | "always"
                ) || args.iter().any(Node::uses_status)
            }
            Node::Prop(base, _) | Node::Star(base) | Node::Not(base) => base.uses_status(),
            Node::Index(left, right) | Node::Bin(_, left, right) => {
                left.uses_status() || right.uses_status()
            }
            Node::Lit(_) | Node::Context(_) => false,
        }
    }
}
