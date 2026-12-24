//! Getting the image: a file over https, or a container image's disk.

use alloc::format;
use alloc::string::{String, ToString as _};

use crate::paths::Paths;
use crate::program::Program;

/// The programs that get one image.
pub struct FetchPlan<'a> {
    pub paths: &'a Paths,
    /// The most bytes an image for this machine can have.
    pub room: u64,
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
mod tests {
    use super::FetchPlan;
    use crate::paths::Paths;

    #[test]
    fn the_download_goes_on_and_never_leaves_https() {
        let paths = Paths::in_container();
        let fetch = FetchPlan {
            paths: &paths,
            room: 77,
        };
        let words = fetch.curl("https://a.example/x.qcow2").words.join(" ");
        assert!(words.contains("--proto =https --proto-redir =https"));
        assert!(words.contains("--continue-at - --output /disk/fetch.part --max-filesize 77 --"));
        assert!(words.ends_with("-- https://a.example/x.qcow2"));
    }

    #[test]
    fn a_container_image_is_copied_and_its_disk_is_unpacked() {
        let paths = Paths::in_container();
        let fetch = FetchPlan {
            paths: &paths,
            room: 77,
        };
        assert_eq!(
            fetch.layers("docker://a.example/x").words.join(" "),
            "--insecure-policy copy --quiet docker://a.example/x dir:/disk/layers"
        );
        assert_eq!(
            FetchPlan::extract("/disk/layers/ab", "disk/x")
                .words
                .join(" "),
            "--extract --to-stdout --file /disk/layers/ab -- disk/x"
        );
        let listed = b"etc/passwd\ndisk/\n./disk/x.img\n";
        assert_eq!(FetchPlan::disk_in(listed).as_deref(), Some("./disk/x.img"));
        assert_eq!(FetchPlan::disk_in(b"disk/\n"), None);
    }

    #[test]
    fn a_layers_disk_is_the_file_under_disk() {
        assert!(FetchPlan::is_disk("disk/losos.qcow2"));
        assert!(FetchPlan::is_disk("./disk/losos.qcow2"));
        assert!(!FetchPlan::is_disk("disk/") && !FetchPlan::is_disk("etc/passwd"));
    }
}
