//! A volume as `docker volume inspect` shows it.

use alloc::string::String;

use serde_json::{json, Value};

use crate::record::Record;

/// A volume mounted on this box, which alone knows how its copies are.
#[derive(Debug, losos_fields::Fields)]
#[fields(new)]
pub struct Mounted<'a> {
    at: String,
    /// The boxes whose copies have every write.
    current: &'a [String],
}

impl Mounted<'_> {
    fn state(&self, record: &Record) -> &'static str {
        match self.current.len() {
            all if all == record.boxes().len() => "ready",
            some if some >= record.majority() => "degraded",
            _ => "stalled",
        }
    }
}

impl Record {
    /// The volume its account calls `name`, `here` when it is mounted here.
    #[must_use]
    pub fn shown(&self, name: &str, here: Option<&Mounted<'_>>) -> Value {
        let mut status = json!({
            "size": self.bytes(),
            "copies": self.boxes().len(),
            "boxes": self.boxes(),
            "state": here.map_or("ready", |here| here.state(self)),
        });
        if let Some(here) = here {
            status["current"] = json!(here.current);
        }
        let at = here.map_or("", |here| here.at.as_str());
        json!({ "Name": name, "Mountpoint": at, "Status": status })
    }
}

#[cfg(test)]
mod tests;
