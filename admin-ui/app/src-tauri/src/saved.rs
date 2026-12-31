//! Boxes this app opened before, in `boxes.json` under the app's data
//! directory: address and pinned certificate, most recently opened first.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, losos_fields::Fields)]
#[fields(get, take(url))]
#[serde(rename_all = "camelCase")]
pub(crate) struct Saved {
    url: String,
    pin: Option<String>,
}

impl Saved {
    /// The addresses of the boxes saved so far.
    pub(crate) fn urls(path: &Path) -> Vec<String> {
        load(path).into_iter().map(Self::into_url).collect()
    }

    /// The box opened last. A phone opens none with a certificate of its
    /// own (`guard`), so there it is the last of the others.
    pub(crate) fn last(path: &Path) -> Option<String> {
        let opens = |saved: &Saved| cfg!(desktop) || saved.pin.is_none();
        load(path).into_iter().find(opens).map(Self::into_url)
    }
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
mod tests;
