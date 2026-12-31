//! The app inside a Flatpak. It may write only the folders its permissions
//! name, and the person's own programs (git, a terminal, systemd) are not
//! there, so the app does itself what `losos` does elsewhere.

use std::path::Path;

pub(crate) struct Sandbox;

impl Sandbox {
    /// Whether this is a Flatpak; Flatpak puts the file in every one.
    pub(crate) fn here() -> bool {
        cfg!(target_os = "linux") && Path::new("/.flatpak-info").exists()
    }

    /// Where the files of the box at `url` are kept: a folder for each box
    /// in the one the Flatpak may write. Not in `~/LosOS`, which a `losos`
    /// outside may sync with the same box.
    #[cfg(desktop)]
    pub(crate) fn folder(home: &Path, url: &str) -> std::path::PathBuf {
        let bare = url.split_once("://").map_or(url, |(_, rest)| rest);
        let host = bare.split('/').next().unwrap_or(bare);
        let plain = |letter: char| match letter {
            '.' | '-' => letter,
            _ if letter.is_alphanumeric() => letter,
            _ => '-',
        };
        home.join("LosOS boxes")
            .join(host.chars().map(plain).collect::<String>())
    }
}

#[cfg(test)]
mod tests;
