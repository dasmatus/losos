//! What a request body asks for when its null keys count as left out. The
//! rule is `losos-documents-core`'s; here it reads lososd's own bodies.

pub(crate) use losos_documents_core::sent::Sent;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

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
