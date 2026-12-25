//! The envelope every tool's answer is in: the answer, and the validation
//! an agent checks its own work against.

use std::fmt::Write as _;

use losos_ctl::boxid::sha256;
use serde_json::{json, Value};

use crate::tools::{Kind, Tool};
use crate::trouble::Trouble;

/// What a call came to.
#[derive(losos_fields::Fields)]
#[fields(get(document, matched), build)]
pub(crate) struct Outcome {
    answer: Value,
    /// The box's own account of it: what it read, or the object it wrote.
    document: Value,
    matched: bool,
}

impl Outcome {
    /// An answer that is its own document.
    pub(crate) fn read(answer: Value) -> Outcome {
        Outcome {
            document: answer.clone(),
            answer,
            matched: true,
        }
    }
}

/// Builds envelopes, and the digests in them.
pub(crate) struct Envelope;

impl Envelope {
    /// The envelope of a call of one of this server's own tools.
    pub(crate) fn of(tool: &Tool, args: &Value, outcome: Result<Outcome, Trouble>) -> Value {
        let mut validation = json!({
            "tool": tool.name(), "route": tool.reach().route(), "options": args,
        });
        let answer = match outcome {
            Ok(Outcome {
                answer,
                document,
                matched,
            }) => {
                let wrote = tool.kind() != Kind::Read;
                validation["status"] = json!(if wrote { "written" } else { "read" });
                validation["digest"] = json!(Envelope::digest(&document));
                validation["document"] = document;
                validation["matched"] = json!(matched);
                answer
            }
            Err(trouble) => {
                let why = trouble.sentence();
                validation["status"] = json!("failed");
                validation["error"] = json!(why);
                validation["matched"] = json!(false);
                json!({ "error": why })
            }
        };
        json!({ "answer": answer, "validation": validation })
    }

    /// The SHA-256 of a document's JSON, in hex.
    pub(crate) fn digest(document: &Value) -> String {
        let canonical = serde_json::to_vec(document).unwrap_or_default();
        let sum = sha256(&canonical);
        sum.iter().fold("sha256:".to_string(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
    }
}
