//! What a [`Fixture`] was asked, read back by the pane tests.

use serde_json::Value;

use super::fixtures::Fixture;

/// The calls a route-table transport recorded, in order.
pub(crate) trait Recorded {
    /// Every (method, path, body) the transport was handed so far.
    fn recorded(&self) -> Vec<(String, String, Value)>;
}

impl Recorded for Fixture {
    fn recorded(&self) -> Vec<(String, String, Value)> {
        self.calls().lock().unwrap().clone()
    }
}
