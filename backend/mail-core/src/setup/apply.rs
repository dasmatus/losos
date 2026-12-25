//! The loop that sends a plan: read, compare, set, remember.

use super::super::refused::Refused;
use alloc::{format, string::String, vec, vec::Vec};

use serde_json::{json, Value};

use super::{Calls, Entry, Found, Plan};
use crate::{Login, Request, Transport};

/// The server a plan is applied to.
struct Server<'wire> {
    transport: &'wire dyn Transport,
    login: &'wire Login,
}

impl Server<'_> {
    fn call(&self, call: Value) -> Result<Value, String> {
        let resp = self
            .transport
            .send(&Request::jmap(self.login, &Calls::envelope(vec![call])))
            .map_err(Refused::into_message)?;
        if resp.status() != 200 {
            return Err(format!(
                "the mail server answered {}: {}",
                resp.status(),
                String::from_utf8_lossy(resp.body())
            ));
        }
        serde_json::from_slice(resp.body()).map_err(|e| format!("not JSON: {e}"))
    }

    /// Bring one type's objects in line; whether that changed anything.
    fn follow(&self, entry: &Entry, found: &mut Found) -> Result<bool, String> {
        let got = self.call(entry.get_call())?;
        let existing: Vec<Value> = Calls::answer(&got, &format!("{}/get", entry.kind()))?
            .get("list")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut set = None;
        if let Some(args) = entry.set_args(&existing, found)? {
            let name = format!("{}/set", entry.kind());
            let resp = self.call(json!([name, args, "s"]))?;
            let done = Calls::answer(&resp, &name)?.clone();
            if let Some(why) = Calls::refused(&done) {
                return Err(format!("{}: {why}", entry.kind()));
            }
            set = Some(done);
        }
        found.remember(entry, &existing, set.as_ref());
        Ok(set.is_some())
    }
}

impl Plan {
    /// Bring the server in line with the plan. Returns how many entries
    /// changed something.
    /// # Errors
    /// When the server cannot be reached or refuses a change.
    pub fn apply(&self, transport: &dyn Transport, login: &Login) -> Result<usize, String> {
        let server = Server { transport, login };
        let mut found = Found::default();
        let mut changed = 0;
        for entry in self.entries() {
            changed += usize::from(server.follow(entry, &mut found)?);
        }
        Ok(changed)
    }
}
