//! Getting the image: a file over https, or a container image's disk.

use std::path::Path;

use anyhow::{ensure, Context as _};

use crate::paths::Paths;
use crate::program::Program;
use crate::spec::Source;
use crate::tries::Tries;

/// The way to one image.
pub(crate) struct Fetch<'a> {
    pub source: &'a Source,
    pub paths: &'a Paths,
    /// The most bytes an image for this machine can have.
    pub room: u64,
}

impl Fetch<'_> {
    /// Download the image to [`Paths::fetched`]. One over https goes on
    /// where the last try broke off.
    ///
    /// # Errors
    /// The place does not answer, or holds no disk.
    pub(crate) async fn run(&self) -> anyhow::Result<()> {
        if self.paths.fetched().exists() {
            return Ok(());
        }
        match self.source {
            Source::Http(from) => {
                Program::output(self.curl(from).command()).await?;
            }
            Source::Registry(from) => self.registry(from).await?,
        }
        std::fs::rename(self.paths.fetching(), self.paths.fetched()).context("keeping the download")
    }

    /// The download: https only, redirects included, and given up after
    /// two minutes without a byte.
    fn curl(&self, from: &str) -> Program {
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
        let mut curl = Program::new("curl", &options).path(&self.paths.fetching());
        curl.words
            .extend(["--max-filesize".into(), self.room.to_string()]);
        curl.words.extend(["--".into(), from.into()]);
        curl
    }

    /// A container disk is an image whose layers put one file in `disk/`.
    async fn registry(&self, from: &str) -> anyhow::Result<()> {
        let layers = self.paths.volume().join("layers");
        Self::clear(&layers)?;
        let words = ["--insecure-policy", "copy", "--quiet", from];
        let mut copy = Program::new("skopeo", &words);
        copy.words.push(format!("dir:{}", layers.display()));
        let mut command = copy.command();
        command.env("TMPDIR", self.paths.volume());
        Program::output(command).await?;
        let found = self.disk_in(&layers).await;
        Self::clear(&layers)?;
        if !matches!(found, Ok(true)) {
            Tries::of(self.paths).begin()?;
        }
        ensure!(found?, "{from} has no disk image in it");
        Ok(())
    }

    /// Unpack the first `disk/` file of any layer to [`Paths::fetching`].
    async fn disk_in(&self, layers: &Path) -> anyhow::Result<bool> {
        for entry in std::fs::read_dir(layers).context("reading the image's layers")? {
            let layer = entry?.path();
            let list = Program::new("tar", &["--list", "--file"]).path(&layer);
            let Ok(names) = Program::output(list.command()).await else {
                continue; // the manifest, not a layer
            };
            let names = String::from_utf8_lossy(&names).into_owned();
            let Some(name) = names.lines().find(|name| Self::is_disk(name)) else {
                continue;
            };
            let mut unpack =
                Program::new("tar", &["--extract", "--to-stdout", "--file"]).path(&layer);
            unpack.words.extend(["--".into(), name.into()]);
            Program::into_file(unpack.command(), &self.paths.fetching(), self.room).await?;
            return Ok(true);
        }
        Ok(false)
    }

    fn is_disk(name: &str) -> bool {
        let name = name.trim_start_matches("./");
        name.starts_with("disk/") && !name.ends_with('/')
    }

    fn clear(folder: &Path) -> anyhow::Result<()> {
        match std::fs::remove_dir_all(folder) {
            Err(why) if why.kind() != std::io::ErrorKind::NotFound => {
                Err(why).with_context(|| format!("clearing {}", folder.display()))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Fetch;
    use crate::paths::Paths;
    use crate::spec::Source;

    #[test]
    fn the_download_goes_on_and_never_leaves_https() {
        let source = Source::Http("https://a.example/x.qcow2".into());
        let paths = Paths::in_container();
        let fetch = Fetch {
            source: &source,
            paths: &paths,
            room: 77,
        };
        let words = fetch.curl("https://a.example/x.qcow2").words.join(" ");
        assert!(words.contains("--proto =https --proto-redir =https"));
        assert!(words.contains("--continue-at - --output /disk/fetch.part --max-filesize 77 --"));
        assert!(words.ends_with("-- https://a.example/x.qcow2"));
    }

    #[test]
    fn a_layers_disk_is_the_file_under_disk() {
        assert!(Fetch::is_disk("disk/losos.qcow2"));
        assert!(Fetch::is_disk("./disk/losos.qcow2"));
        assert!(!Fetch::is_disk("disk/") && !Fetch::is_disk("etc/passwd"));
    }
}
