//! What `POST /api/reports` takes.

use alloc::string::{String, ToString};

use serde_json::Value;

use super::{App, Limit, Reason, Refused};

/// A new report as `POST /api/reports` takes it.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(
    get(about, reference, note),
    copy(app, reason),
    set(app),
    take(about, reference, note),
    build
)]
pub struct NewReport {
    app: App,
    about: Option<String>,
    reference: String,
    reason: Reason,
    note: String,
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
mod tests;
