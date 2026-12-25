//! What curl printed, read as the box's answer.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use crate::trouble::Trouble;

/// What a finished curl leaves behind. Its standard output ends with the
/// status code on a line of its own (`-w '\n%{http_code}'`).
#[derive(Debug, Clone)]
pub struct Printed {
    exit: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Printed {
    /// A curl that ended with the code `exit`; none when a signal ended it.
    #[must_use]
    pub fn new(exit: Option<i32>, stdout: Vec<u8>, stderr: Vec<u8>) -> Self {
        Self {
            exit,
            stdout,
            stderr,
        }
    }

    /// The status code and the answer, JSON or text. `writes` when the call
    /// may have changed something.
    pub(crate) fn read(&self, writes: bool) -> Result<(u16, Value), Trouble> {
        if self.exit != Some(0) {
            let why = String::from_utf8_lossy(&self.stderr);
            return Err(Trouble::silent(self.exit.filter(|_| writes), &why));
        }
        let text = String::from_utf8_lossy(&self.stdout);
        let (body, code) = text.rsplit_once('\n').unwrap_or(("", &text));
        let code = code.trim().parse();
        let code = code.map_err(|_| Trouble::silent(None, "no status"))?;
        let answer = serde_json::from_str(body).unwrap_or_else(|_| Value::String(body.to_string()));
        Ok((code, answer))
    }
}
