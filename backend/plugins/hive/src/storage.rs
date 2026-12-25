//! `GET /api/hive/storage`: the storage the paired boxes have together, as
//! `losos-volumes survey` tells it (`backend/volumes-core/src/survey.rs`).

use losos_plugin::{exec, Error, Response};
use serde_json::{json, Value};

pub struct Storage;

impl Storage {
    /// The survey, or `{ on: false }` on a box that is not in the mesh and so
    /// has no such program. One that fails is an error: the page then keeps
    /// its last figures and says that they are old.
    #[must_use]
    pub fn read() -> Response {
        let out = exec::Command::new("losos-volumes")
            .arg("survey")
            .timeout_ms(40_000)
            .output();
        let told = match out {
            Ok(out) => Self::told(out.status, &out.stdout_string()),
            Err(Error::TimedOut) => None,
            Err(_) => Some(json!({ "on": false })),
        };
        match told {
            Some(told) => Response::ok(&told),
            None => Response::error(503, "the boxes' storage could not be read"),
        }
    }

    /// The survey in the program's exit status and line, if it is whole.
    #[must_use]
    pub fn told(status: i32, line: &str) -> Option<Value> {
        let survey: Option<Value> = serde_json::from_str(line).ok();
        survey.filter(|survey| status == 0 && survey["on"] == true)
    }
}
