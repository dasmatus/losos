//! `POST /api/apps/compose`: the body an app is sent in, checked.

use super::model::{invalid, validate_release};
use serde_json::Value;
/// The most a Compose app may send: its compose file, every file beside it,
/// and how many files that may be.
pub const MAX_COMPOSE_BYTES: usize = 256 * 1024;
pub const MAX_APP_FILES_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_APP_FILES: usize = 500;

/// `POST /api/apps/compose`.
#[derive(Debug, Clone, PartialEq)]
pub struct ComposeRequest {
    pub release: String,
    pub title: Option<String>,
    /// The compose file as written, YAML or JSON.
    pub compose: String,
    /// The files beside it, by path relative to it.
    pub files: Vec<(String, String)>,
}

/// A file an app ships: relative, plain names, no `..`, nothing hidden at
/// the top that the box keeps for itself.
fn is_app_path(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 255
        && !p.starts_with('/')
        && p.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+' | '@'))
        })
}

impl ComposeRequest {
    pub(crate) fn parse(body: &Value) -> anyhow::Result<Self> {
        let release = body
            .get("release")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default()
            .to_string();
        validate_release(&release)?;
        let title = match body.get("title") {
            None | Some(Value::Null) => None,
            Some(Value::String(t)) if t.trim().is_empty() => None,
            Some(Value::String(t)) if t.chars().count() <= 80 && !t.contains(['\n', '\0']) => {
                Some(t.trim().to_string())
            }
            Some(_) => return invalid("The title must be one line of at most 80 characters."),
        };
        let compose = match body.get("compose") {
            Some(Value::String(c)) if c.trim().is_empty() => {
                return invalid("The compose file is empty.")
            }
            Some(Value::String(c)) if c.len() > MAX_COMPOSE_BYTES => {
                return invalid("The compose file is too large.")
            }
            Some(Value::String(c)) if c.contains('\0') => {
                return invalid("The compose file has a NUL byte in it.")
            }
            Some(Value::String(c)) => c.clone(),
            Some(v @ Value::Object(_)) => serde_json::to_string(v)?,
            _ => return invalid("Send the compose file as text."),
        };
        let mut files = Vec::new();
        let mut total = 0;
        match body.get("files") {
            None | Some(Value::Null) => {}
            Some(Value::Object(map)) => {
                if map.len() > MAX_APP_FILES {
                    return invalid(format!("An app can ship at most {MAX_APP_FILES} files."));
                }
                for (path, text) in map {
                    if !is_app_path(path) {
                        return invalid(format!(
                            "The file name {path} is not one the box accepts."
                        ));
                    }
                    let Some(text) = text.as_str() else {
                        return invalid(format!("The file {path} must be text."));
                    };
                    total += text.len();
                    if total > MAX_APP_FILES_BYTES {
                        return invalid("The app's files are too large together.");
                    }
                    files.push((path.clone(), text.to_string()));
                }
            }
            Some(_) => return invalid("The files must be a map of names to text."),
        }
        // A file and a folder of the same name cannot both exist.
        for (path, _) in &files {
            if files
                .iter()
                .any(|(other, _)| other.starts_with(&format!("{path}/")))
            {
                return invalid(format!("{path} is both a file and a folder."));
            }
        }
        Ok(ComposeRequest {
            release,
            title,
            compose,
            files,
        })
    }
}
