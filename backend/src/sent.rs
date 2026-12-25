//! What a request body asks for, when a caller spelled out what it left out:
//! GraphQL hands a route every key of an input, null for one with no value,
//! and an object read back from the box carries the keys of the other kinds
//! as null.

use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// A body in which a key that is null counts as left out, at any depth.
/// Not for one where null means something of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Sent<T>(pub(crate) T);

impl<T: DeserializeOwned> Sent<T> {
    /// Reads `body` that way.
    ///
    /// # Errors
    /// What is wrong with the body.
    pub(crate) fn read(mut body: Value) -> serde_json::Result<T> {
        Sent::<T>::tidy(&mut body);
        serde_json::from_value(body)
    }

    fn tidy(value: &mut Value) {
        match value {
            Value::Object(keys) => {
                keys.retain(|_, kept| !kept.is_null());
                keys.values_mut().for_each(Sent::<T>::tidy);
            }
            Value::Array(items) => items.iter_mut().for_each(Sent::<T>::tidy),
            _ => {}
        }
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Sent<T> {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        let body = Value::deserialize(source)?;
        Sent::<T>::read(body).map(Sent).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Asked {
        name: String,
        #[serde(default)]
        note: String,
        #[serde(default)]
        inside: Vec<Asked>,
    }

    #[test]
    fn a_null_key_is_one_left_out_at_any_depth() {
        let said = json!({
            "name": "a", "note": null, "other": null,
            "inside": [{ "name": "b", "note": null, "inside": null }],
        });
        let left_out = json!({ "name": "a", "inside": [{ "name": "b" }] });
        assert_eq!(
            Sent::<Asked>::read(said).unwrap(),
            serde_json::from_value(left_out).unwrap()
        );
    }

    #[test]
    fn what_was_wrong_without_the_nulls_still_is() {
        assert!(Sent::<Asked>::read(json!({ "name": null })).is_err());
        assert!(Sent::<Asked>::read(json!({ "name": "a", "other": 1 })).is_err());
        assert!(serde_json::from_str::<Sent<Asked>>("{\"name\": \"a\", \"note\": 1}").is_err());
        // An item of a list is not a key.
        assert!(Sent::<Asked>::read(json!({ "name": "a", "inside": [null] })).is_err());
    }

    /// `body` with every other key of `kinds` beside it as null, the way a
    /// field of the schema answers.
    fn answered(mut body: Value, kinds: &[&str]) -> Value {
        for key in kinds {
            if body.get(key).is_none() {
                body[key] = Value::Null;
            }
        }
        body
    }

    #[test]
    fn password_rules_read_back_are_taken() {
        let keys = ["min", "of", "any", "times", "total", "regex"];
        let rules: Vec<Value> = [
            json!({ "kind": "length", "min": 12 }),
            json!({ "kind": "count", "of": "digit", "min": 2 }),
            json!({ "kind": "avoids", "any": ["losos"] }),
            json!({ "kind": "leapYear" }),
        ]
        .into_iter()
        .map(|check| json!({ "label": null, "check": answered(check, &keys) }))
        .collect();
        let read = Sent::<crate::password_rules::PasswordRules>::read(json!({ "rules": rules }));
        assert_eq!(read.unwrap().rules.len(), 4);
    }

    #[test]
    fn an_assistant_an_area_and_a_skill_take_nulls() {
        let assistant = json!({
            "slug": "gardener", "display": "Gardener", "clearance": "internal", "prompt": null,
            "owner": null, "enabled": null, "model": null, "color": null, "icon": null, "mcps": null,
        });
        let assistant = Sent::<crate::tag::Assistant>::read(assistant).unwrap();
        assert!(assistant.enabled && assistant.owner.is_empty());
        let area = json!({ "kind": "cloud", "ref": "/", "level": "private", "owner": null });
        assert!(Sent::<crate::tag::Area>::read(area).is_ok());
        let skill =
            json!({ "slug": "a", "display": "A", "prompt": "p", "owner": null, "builtin": null });
        assert!(!Sent::<crate::tag::Skill>::read(skill).unwrap().builtin);
    }

    #[test]
    fn a_job_and_a_bucket_take_nulls() {
        let job =
            json!({ "image": "i", "vcpu": 1, "memoryMib": 1, "maxSeconds": 1, "command": null });
        let job = Sent::<losos_jobs::Ask>::read(job).unwrap();
        assert_eq!(job.command, Vec::<String>::new());
        let bucket = json!({
            "endpoint": "https://s3.example.org", "bucket": "b", "accessKeyId": "k",
            "prefix": null, "region": null, "secretAccessKey": null, "storageClass": null,
        });
        let bucket = Sent::<crate::backup::TargetInput>::read(bucket).unwrap();
        assert!(bucket.prefix.is_empty() && bucket.secret_access_key.is_none());
    }
}
