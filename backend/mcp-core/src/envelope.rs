//! The envelope every tool's answer is in: the answer, and the validation
//! an agent checks its own work against. It needs the document as the box
//! now carries it, so a bare body would not do.

// { "answer": … what the field answered …,
//   "validation": { "tool", "route", "options", "status",
//                   "document", "digest", "matched" } }
//
// `route` is the GraphQL field that was asked, or the path or file of a tool
// that has none. `status` is `read`, `written` (a second request confirms the
// effect) or `failed` (with `error`, no document; the MCP answer then has
// `isError`). A hand-made write's `document` is the slice of `tagView` with
// the object it named, `digest` the SHA-256 of that document, and `matched`
// whether the box agrees with the write's own `options`.

use alloc::string::{String, ToString};
use core::fmt::Write as _;

use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};

use crate::tools::{Kind, Tool};
use crate::trouble::Trouble;

/// What a call came to.
pub(crate) struct Outcome {
    answer: Value,
    /// The box's own account of it: what it read, or the object it wrote.
    document: Value,
    matched: bool,
}

impl Outcome {
    /// What a write answered, the object as the box now carries it, and
    /// whether that is what was asked for.
    pub(crate) fn written(answer: Value, document: Value, matched: bool) -> Outcome {
        Outcome {
            answer,
            document,
            matched,
        }
    }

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
        let sum = Sha256::digest(&canonical);
        sum.iter().fold("sha256:".to_string(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
    }
}
