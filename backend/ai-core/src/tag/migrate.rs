//! Reading a `tag.json` written before the three visibilities. Its levels
//! were free text: `everyday` meant everything on the box, readable by
//! everyone, and reads as internal; any other unknown word reads as
//! private, the safe side.

use alloc::borrow::ToOwned;

use losos_visibility::Visibility;
use serde_json::Value;

use super::State;

impl State {
    /// The state `raw` holds, in the old shape or the new one; `None` when
    /// it holds none.
    #[must_use]
    pub fn migrated(raw: &str) -> Option<State> {
        let mut value: Value = serde_json::from_str(raw).ok()?;
        Self::map_levels(&mut value);
        serde_json::from_value(value).ok()
    }

    fn map_levels(value: &mut Value) {
        let Some(object) = value.as_object_mut() else {
            return;
        };
        // The old ranked level list; nothing reads it.
        object.remove("levels");
        for (list, field) in [("areas", "level"), ("assistants", "clearance")] {
            let Some(items) = object.get_mut(list).and_then(Value::as_array_mut) else {
                continue;
            };
            items
                .iter_mut()
                .filter_map(|item| item.get_mut(field))
                .for_each(Self::map_level);
        }
        if let Some(clearances) = object.get_mut("clearances").and_then(Value::as_object_mut) {
            clearances.values_mut().for_each(Self::map_level);
        }
    }

    fn map_level(slot: &mut Value) {
        let Some(name) = slot.as_str() else {
            return;
        };
        let level = match name {
            "everyday" => Self::default_clearance(),
            known => Visibility::parse(known).unwrap_or(Visibility::Private),
        };
        *slot = Value::from(level.as_str().to_owned());
    }
}

#[cfg(test)]
mod tests;
