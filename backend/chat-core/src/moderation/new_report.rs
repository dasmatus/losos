//! What `POST /api/reports` takes.

use alloc::string::{String, ToString};

use serde_json::Value;

use super::{App, Limit, Reason, Refused};

/// A new report as `POST /api/reports` takes it.
#[derive(Debug, Clone, PartialEq)]
pub struct NewReport {
    pub app: App,
    pub about: Option<String>,
    pub reference: String,
    pub reason: Reason,
    pub note: String,
}

impl NewReport {
    /// The body `{"app", "ref", "reason", "about"?, "note"?}`, read.
    /// `names` says whether a text is a sign-in name of this box's.
    ///
    /// # Errors
    /// When a part is missing or not one the queue takes.
    pub fn parse(doc: &Value, names: impl Fn(&str) -> bool) -> Result<NewReport, Refused> {
        let text = |key: &str| doc.get(key).and_then(Value::as_str).map(str::trim);
        let Some(app) = text("app").and_then(App::parse) else {
            return Err(Refused::new(400, "app must be one of the box's apps"));
        };
        let Some(reason) = text("reason").and_then(Reason::parse) else {
            return Err(Refused::new(
                400,
                "reason must be spam, abuse, sexual, child or other",
            ));
        };
        let reference = text("ref").unwrap_or_default();
        if reference.is_empty()
            || reference.len() > Limit::Reference.value()
            || reference.chars().any(char::is_control)
        {
            return Err(Refused::new(
                400,
                "ref names the thing reported, in one line",
            ));
        }
        let about = text("about").filter(|name| !name.is_empty());
        if about.is_some_and(|name| !names(name)) {
            return Err(Refused::new(400, "about must be a sign-in name"));
        }
        // A report of a child being harmed carries the reference and nothing a
        // reporter wrote about what they saw.
        let note = if reason == Reason::Child {
            String::new()
        } else {
            let note = text("note").unwrap_or_default();
            note.chars().take(Limit::Note.value()).collect()
        };
        Ok(NewReport {
            app,
            about: about.map(str::to_string),
            reference: reference.to_string(),
            reason,
            note,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{App, NewReport, Refused};
    use serde_json::{json, Value};

    fn parse(doc: &Value) -> Result<NewReport, Refused> {
        NewReport::parse(doc, |name| {
            name.bytes().all(|byte| byte.is_ascii_lowercase())
        })
    }

    #[test]
    fn a_report_is_a_reference_and_a_reason() {
        let report = parse(&json!({
            "app": "mail", "ref": "Mabc", "reason": "spam", "about": "eva", "note": " buy now "
        }))
        .unwrap();
        assert_eq!(report.app, App::Mail);
        assert_eq!(report.note, "buy now");
        for refused in [
            json!({"app": "fax", "ref": "x", "reason": "spam"}),
            json!({"app": "mail", "ref": "", "reason": "spam"}),
            json!({"app": "mail", "ref": "x", "reason": "rude"}),
            json!({"app": "mail", "ref": "x", "reason": "spam", "about": "Eva!"}),
        ] {
            assert_eq!(parse(&refused).unwrap_err().status, 400);
        }
    }

    #[test]
    fn a_child_report_keeps_no_words() {
        let report = parse(&json!({
            "app": "mail", "ref": "Mabc", "reason": "child", "note": "what I saw"
        }))
        .unwrap();
        assert_eq!(report.note, "");
    }
}
