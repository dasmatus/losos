//! A change a person asks for (`POST /api/pictures`).

use alloc::format;
use alloc::string::String;

use serde_json::Value;

use super::Blur;

/// What to change. Each field is optional.
#[derive(Debug, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(nudity_check, details_check), copy(blur), with, build)]
pub struct Change {
    blur: Option<Blur>,
    nudity_check: Option<bool>,
    details_check: Option<bool>,
}

impl Change {
    /// Read a change strictly: unknown fields and wrong types are refused.
    /// # Errors
    /// The sentence saying what the body got wrong.
    pub fn parse(doc: &Value) -> Result<Change, String> {
        let Some(map) = doc.as_object() else {
            return Err("the body must be a JSON object".into());
        };
        let mut change = Change::default();
        for (key, value) in map.iter().filter(|(_, value)| !value.is_null()) {
            match key.as_str() {
                "blur" => {
                    change.blur = Some(
                        value
                            .as_str()
                            .and_then(Blur::parse)
                            .ok_or("blur is everyone, strangers or nobody")?,
                    );
                }
                "nudityCheck" => {
                    change.nudity_check =
                        Some(value.as_bool().ok_or("nudityCheck is true or false")?);
                }
                "detailsCheck" => {
                    change.details_check =
                        Some(value.as_bool().ok_or("detailsCheck is true or false")?);
                }
                other => return Err(format!("{other} is not a picture setting")),
            }
        }
        Ok(change)
    }
}
