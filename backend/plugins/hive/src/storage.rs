//! `GET /api/hive/storage`: the storage the paired boxes have together, as
//! `losos-volumes survey` tells it (`backend/volumes/src/survey.rs`).

use losos_plugin::exec;
use serde_json::{json, Value};

pub struct Storage;

impl Storage {
    /// The survey, or `{ on: false }` on a box that is not in the mesh.
    #[must_use]
    pub fn read() -> Value {
        let out = exec::Command::new("losos-volumes")
            .arg("survey")
            .timeout_ms(40_000)
            .output();
        match out {
            Ok(out) => Self::told(out.status, &out.stdout_string()),
            Err(_) => Self::off(),
        }
    }

    /// Read the program's exit status and its line.
    #[must_use]
    pub fn told(status: i32, line: &str) -> Value {
        let survey: Option<Value> = serde_json::from_str(line).ok();
        survey
            .filter(|survey| status == 0 && survey["on"] == true)
            .unwrap_or_else(Self::off)
    }

    fn off() -> Value {
        json!({ "on": false })
    }
}
