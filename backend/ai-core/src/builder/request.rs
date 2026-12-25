//! What the owner asked for, read and checked.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use losos_widget::{validate_files, WidgetFile};
use serde_json::Value;

use super::{Kind, Limit, Refused};

/// A checked request to start a build.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(prompt, base, lang), copy(kind), build)]
pub struct Request {
    kind: Kind,
    prompt: String,
    /// The widget or app to change, when it is not a new one.
    base: Option<Vec<WidgetFile>>,
    /// The language to write in, one of the admin page's own.
    lang: String,
}

impl Request {
    /// Read `{"prompt", "kind"?, "base"?, "lang"?}` and check it. `kind` is
    /// `"widget"` when left out. An app to change is its source as a string.
    ///
    /// # Errors
    /// A sentence for a 400.
    pub fn parse(doc: &Value) -> Result<Request, Refused> {
        let kind = match doc.get("kind").and_then(Value::as_str) {
            None | Some("widget") => Kind::Widget,
            Some("app") => Kind::App,
            Some(_) => return Err(Refused::new(400, "the builder writes widgets and apps")),
        };
        let prompt = Self::read_prompt(doc, kind)?;
        let base = Self::read_base(doc, kind)?;
        if let Some(files) = &base {
            Self::check_base(files, kind)?;
        }
        let lang = match doc.get("lang").and_then(Value::as_str) {
            None => "en",
            Some(code) if Self::language(code).is_some() => code,
            Some(_) => return Err(Refused::new(400, "the language is not one the page is in")),
        };
        Ok(Request {
            kind,
            prompt,
            base,
            lang: lang.to_string(),
        })
    }

    /// The name of a language the page is in, by its code.
    pub(crate) fn language(code: &str) -> Option<&'static str> {
        match code {
            "en" => Some("English"),
            "sk" => Some("Slovak"),
            "de" => Some("German"),
            _ => None,
        }
    }

    /// The description: 1 to [`Limit::PromptChars`] characters, with no
    /// control characters but newlines and tabs.
    fn read_prompt(doc: &Value, kind: Kind) -> Result<String, Refused> {
        let prompt = doc
            .get("prompt")
            .and_then(Value::as_str)
            .map_or("", str::trim);
        if prompt.is_empty() {
            let noun = kind.noun();
            return Err(Refused::new(400, format!("describe the {noun} you want")));
        }
        let most = Limit::PromptChars.value();
        if prompt.chars().count() > most {
            return Err(Refused::new(
                400,
                format!("the description is longer than {most} characters"),
            ));
        }
        if prompt
            .chars()
            .any(|letter| letter.is_control() && letter != '\n' && letter != '\t')
        {
            return Err(Refused::new(
                400,
                "the description has a control character in it",
            ));
        }
        Ok(prompt.to_string())
    }

    /// The widget or app to change; a blank one is none.
    fn read_base(doc: &Value, kind: Kind) -> Result<Option<Vec<WidgetFile>>, Refused> {
        match (kind, doc.get("base")) {
            (_, None | Some(Value::Null)) => Ok(None),
            (_, Some(Value::String(source))) if source.trim().is_empty() => Ok(None),
            (_, Some(Value::String(source))) => Ok(Some(vec![WidgetFile::new(
                kind.source_file().to_string(),
                source.clone(),
            )])),
            (Kind::Widget, Some(files)) => losos_widget::parse_files(files)
                .map(Some)
                .ok_or_else(|| Refused::new(400, "the widget to change is not a list of files")),
            (Kind::App, Some(_)) => Err(Refused::new(400, "the app to change is not its source")),
        }
    }

    /// A widget to change is one the box would keep, and either fits
    /// [`Limit::BaseBytes`].
    fn check_base(files: &[WidgetFile], kind: Kind) -> Result<(), Refused> {
        if kind == Kind::Widget {
            validate_files(files).map_err(|why| Refused::new(400, why.reason()))?;
        }
        let bytes: usize = files.iter().map(|file| file.content().len()).sum();
        let most = Limit::BaseBytes.value();
        if bytes > most {
            let noun = kind.noun();
            return Err(Refused::new(
                400,
                format!(
                    "this {noun} is too large for the builder to change; it changes {noun}s of up to {} KiB",
                    most / 1024
                ),
            ));
        }
        Ok(())
    }
}
