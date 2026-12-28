//! The files an app is sent with, beside its compose file.

use super::Invalid;
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::{Map, Value};

/// The most an app may ship beside its compose file.
enum Limit {
    Files,
    Bytes,
}

impl Limit {
    fn most(&self) -> usize {
        match self {
            Self::Files => 500,
            Self::Bytes => 4 * 1024 * 1024,
        }
    }
}

/// The `files` of a request: a map of names to text.
pub(super) struct SentFiles;

impl SentFiles {
    /// Every file, by its path beside the compose file.
    pub(super) fn read(sent: Option<&Value>) -> Result<Vec<(String, String)>, Invalid> {
        let files = match sent {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Object(map)) => Self::each(map)?,
            Some(_) => {
                return Err(Invalid::new(
                    "The files must be a map of names to text.".into(),
                ));
            }
        };
        // A file and a folder of the same name cannot both exist.
        for (path, _) in &files {
            let folder = format!("{path}/");
            if files.iter().any(|(other, _)| other.starts_with(&folder)) {
                return Err(Invalid::new(format!("{path} is both a file and a folder.")));
            }
        }
        Ok(files)
    }

    fn each(map: &Map<String, Value>) -> Result<Vec<(String, String)>, Invalid> {
        if map.len() > Limit::Files.most() {
            return Err(Invalid::new(format!(
                "An app can ship at most {} files.",
                Limit::Files.most()
            )));
        }
        let mut files = Vec::new();
        let mut total = 0;
        for (path, text) in map {
            if !Self::is_path(path) {
                return Err(Invalid::new(format!(
                    "The file name {path} is not one the box accepts."
                )));
            }
            let Some(text) = text.as_str() else {
                return Err(Invalid::new(format!("The file {path} must be text.")));
            };
            total += text.len();
            if total > Limit::Bytes.most() {
                return Err(Invalid::new(
                    "The app's files are too large together.".into(),
                ));
            }
            files.push((path.clone(), text.to_string()));
        }
        Ok(files)
    }

    /// A file an app ships: relative, plain names, no `.` or `..`.
    fn is_path(path: &str) -> bool {
        !path.is_empty()
            && path.len() <= 255
            && !path.starts_with('/')
            && path.split('/').all(|part| {
                !part.is_empty()
                    && part != "."
                    && part != ".."
                    && part.chars().all(|letter| {
                        letter.is_ascii_alphanumeric()
                            || matches!(letter, '.' | '_' | '-' | '+' | '@')
                    })
            })
    }
}
