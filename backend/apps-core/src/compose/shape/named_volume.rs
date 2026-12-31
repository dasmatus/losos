//! What a volume the Compose file defines may ask for.

use alloc::format;

use serde_json::Value;

use crate::apps::Refusal;

/// One entry of the file's top-level `volumes`.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct NamedVolume<'a> {
    name: &'a str,
    def: &'a Value,
}

impl NamedVolume<'_> {
    /// Every app's files are in the pool while the box is in one, so asking
    /// for that driver changes nothing, and any other is refused.
    pub(super) fn check(&self) -> Result<(), Refusal> {
        let Self { name, def } = self;
        let pool = match def.get("driver").and_then(Value::as_str) {
            Some("losos") => true,
            Some("local") | None => false,
            Some(_) => return self.outside(),
        };
        if def.get("external").and_then(Value::as_bool) == Some(true) {
            return self.outside();
        }
        let asked = def.get("driver_opts").and_then(Value::as_object);
        if asked.is_none_or(serde_json::Map::is_empty) {
            return Ok(());
        }
        if pool {
            return Refusal::because(format!(
                "The volume {name} sets its own size or copies (driver_opts). The box chooses \
                 those for its apps. Take driver_opts out."
            ));
        }
        self.outside()
    }

    fn outside(&self) -> Result<(), Refusal> {
        Refusal::because(format!(
            "The volume {} asks for a driver or for something outside the app, which apps on \
             this box cannot have.",
            self.name
        ))
    }
}
