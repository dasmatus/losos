//! The JMAP envelope around calls, and finding one call's answer.

use alloc::string::{String, ToString};

use serde_json::{json, Value};

use crate::fields::Fields;
use crate::Refused;

/// The answers to one JMAP request.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Answers<'doc>(&'doc Value);

impl<'doc> Answers<'doc> {
    /// A JMAP request body of `calls`.
    #[must_use]
    pub fn envelope(calls: &[Value]) -> Value {
        json!({
            "using": [
                "urn:ietf:params:jmap:core",
                "urn:ietf:params:jmap:mail",
                "urn:ietf:params:jmap:submission",
            ],
            "methodCalls": calls,
        })
    }

    /// The answer to call number `tag`, or the reason it failed.
    /// # Errors
    /// When the server refused the call or did not answer it.
    pub fn of(self, name: &str, tag: &str) -> Result<&'doc Value, Refused> {
        let calls = Fields::new(self.0)
            .list("methodResponses")
            .ok_or_else(|| Refused::odd("no methodResponses"))?;
        for call in calls {
            let (Some(answered), Some(args), Some(tagged)) = (
                call.get(0).and_then(Value::as_str),
                call.get(1),
                call.get(2).and_then(Value::as_str),
            ) else {
                continue;
            };
            if tagged != tag {
                continue;
            }
            if answered == "error" {
                return Err(Self::refusal(name, args));
            }
            if answered == name {
                return Ok(args);
            }
        }
        Err(Refused::odd(name))
    }

    fn refusal(name: &str, args: &Value) -> Refused {
        let kind = Fields::new(args).text("type").unwrap_or("");
        tracing::warn!(call = name, kind, ?args, "the mail server refused a call");
        if kind == "notFound" || kind == "invalidArguments" {
            Refused::no_message(404)
        } else {
            Refused::odd(name)
        }
    }

    /// The one message an `Email/get` asked for.
    pub(crate) fn email(self) -> Result<&'doc Value, Refused> {
        Fields::new(self.of("Email/get", "g")?)
            .list("list")
            .and_then(|a| a.first())
            .ok_or_else(|| Refused::no_message(404))
    }

    /// The first reason a `/set` call gave for not doing what was asked.
    pub(crate) fn set_failure(args: &Value) -> Option<String> {
        ["notCreated", "notUpdated", "notDestroyed"]
            .iter()
            .filter_map(|k| args.get(*k).and_then(Value::as_object))
            .flat_map(|m| m.values())
            .next()
            .map(|e| {
                Fields::new(e)
                    .text("description")
                    .or_else(|| Fields::new(e).text("type"))
                    .unwrap_or("refused")
                    .to_string()
            })
    }
}
