//! Getting the image: a file over https, or a container image's disk.

use alloc::format;
use alloc::string::{String, ToString as _};

use crate::paths::Paths;
use crate::program::Program;

/// The programs that get one image.
#[derive(losos_fields::Fields)]
#[fields(get, new)]
pub struct FetchPlan<'a> {
    paths: &'a Paths,
    /// The most bytes an image for this machine can have.
    room: u64,
}

impl FetchPlan<'_> {
    /// The download: https only, redirects included, and given up after
    /// two minutes without a byte.
    #[must_use]
    pub fn curl(&self, from: &str) -> Program {
        let options = [
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--speed-limit",
            "1",
            "--speed-time",
            "120",
            "--retry",
            "5",
            "--continue-at",
            "-",
            "--output",
        ];
        Program::new("curl", &options)
            .word(self.paths.fetching())
            .word("--max-filesize")
            .word(self.room.to_string())
            .word("--")
            .word(from)
    }

    /// Copy a container image's layers to [`Paths::layers`].
    #[must_use]
    pub fn layers(&self, from: &str) -> Program {
        Program::new("skopeo", &["--insecure-policy", "copy", "--quiet", from])
            .word(format!("dir:{}", self.paths.layers()))
    }

    /// List the files of the layer at `layer`.
    #[must_use]
    pub fn list(layer: &str) -> Program {
        Program::new("tar", &["--list", "--file"]).word(layer)
    }

    /// Write the layer's file `name` to the output.
    #[must_use]
    pub fn extract(layer: &str, name: &str) -> Program {
        Program::new("tar", &["--extract", "--to-stdout", "--file"])
            .word(layer)
            .word("--")
            .word(name)
    }

    /// The disk among a layer's files. A container disk is an image whose
    /// layers put one file in `disk/`.
    #[must_use]
    pub fn disk_in(listed: &[u8]) -> Option<String> {
        let names = String::from_utf8_lossy(listed);
        let found = names.lines().find(|name| Self::is_disk(name));
        found.map(String::from)
    }

    fn is_disk(name: &str) -> bool {
        let name = name.trim_start_matches("./");
        name.starts_with("disk/") && !name.ends_with('/')
    }
}

#[cfg(test)]
mod tests;
