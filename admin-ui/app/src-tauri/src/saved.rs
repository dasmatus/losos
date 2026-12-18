//! Boxes this app opened before, in `boxes.json` under the app's data
//! directory: address and pinned certificate, most recently opened first.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Saved {
    pub(crate) url: String,
    pub(crate) pin: Option<String>,
}

/// Boxes saved so far; a missing or unparsable file is an empty list.
pub(crate) fn load(path: &Path) -> Vec<Saved> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

/// Remember `url`, opened with `pin`, first; any earlier entry for `url`
/// is replaced. Written to `<path>.tmp`, then renamed over `path`.
pub(crate) fn remember(path: &Path, url: &str, pin: Option<String>) -> std::io::Result<()> {
    let mut list = load(path);
    list.retain(|saved| saved.url != url);
    list.insert(
        0,
        Saved {
            url: url.to_string(),
            pin,
        },
    );
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_vec_pretty(&list).map_err(std::io::Error::other)?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// The pinned certificate saved for `url`, if any.
pub(crate) fn pin_for<'a>(list: &'a [Saved], url: &str) -> Option<&'a str> {
    list.iter().find(|saved| saved.url == url)?.pin.as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_an_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load(&dir.path().join("boxes.json")), Vec::new());
    }

    #[test]
    fn remember_puts_the_newest_first_and_replaces_the_same_url() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("boxes.json");
        let a = "https://a.local";
        let b = "https://b.local";
        remember(&path, a, Some("old".to_string())).unwrap();
        remember(&path, b, None).unwrap();
        remember(&path, a, Some("new".to_string())).unwrap();
        assert_eq!(
            load(&path),
            vec![
                Saved {
                    url: a.to_string(),
                    pin: Some("new".to_string()),
                },
                Saved {
                    url: b.to_string(),
                    pin: None,
                },
            ]
        );
    }

    #[test]
    fn a_garbage_file_is_an_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("boxes.json");
        std::fs::write(&path, "not json at all").unwrap();
        assert_eq!(load(&path), Vec::new());
    }
}
