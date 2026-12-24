//! `mesh_folder`: the mesh configuration mirror as a hivemind folder. Each
//! box writes only its own copy, `<box>/modules/overrides.nix` and its
//! signature, and gathers every paired box's; which copy it takes is the
//! mesh sync's call (`crate::losos::cmd_mesh_sync`, `crate::mesh_sign`). The
//! folder's key is no secret: the signatures decide what is taken.

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Context as _;

use crate::autoprovision::MirrorPath;
use crate::mesh_sign::Seal;

/// One box's copy in the folder: its name, its text and its signature file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshCopy {
    pub box_name: String,
    pub text: String,
    pub seal: Option<String>,
}

impl MeshCopy {
    /// What a mark records this copy by: the SHA-256 of its text and seal.
    #[must_use]
    pub fn sha(&self) -> String {
        let mut bytes = self.text.clone().into_bytes();
        bytes.push(0);
        bytes.extend(self.seal.as_deref().unwrap_or_default().as_bytes());
        MeshFolder::hex(ring::digest::digest(&ring::digest::SHA256, &bytes).as_ref())
    }
}

/// A folder in this box's hivemind service, reached on its control socket.
/// Its id and key are derived from two labels; the configuration mirror's
/// are [`MeshFolder::new`]'s, the Swarm's join folder has its own.
pub struct MeshFolder {
    socket: PathBuf,
    folder: String,
    key: String,
}

impl MeshFolder {
    pub fn new(socket: impl Into<PathBuf>) -> Self {
        Self::named(
            socket,
            "losos mesh configuration folder v1",
            "losos mesh configuration key v1",
        )
    }

    /// The folder whose id and key are the SHA-256 of these two labels.
    pub fn named(socket: impl Into<PathBuf>, folder: &str, key: &str) -> Self {
        let derived = |text: &str| {
            Self::hex(ring::digest::digest(&ring::digest::SHA256, text.as_bytes()).as_ref())
        };
        Self {
            socket: socket.into(),
            folder: derived(folder)[..32].to_string(),
            key: derived(key),
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
    }

    fn unhex(text: &str) -> Option<Vec<u8>> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
            .collect()
    }

    /// How hivemind says a path is not in the folder (`Error::Missing`).
    fn nothing_here() -> &'static str {
        "the object is not here"
    }

    /// Where a box's copy of a file lives in the folder.
    fn path(box_name: &str, file: &str) -> String {
        format!("{box_name}/{file}")
    }

    /// Every box's copy, after gathering the folder from every paired box.
    /// A hivemind service that does not answer is a
    /// [`crate::config_repo::NotUp`]: the mesh is just not there yet.
    /// # Errors
    /// With `NotUp`, or when a copy cannot be read.
    pub fn copies(&self) -> anyhow::Result<Vec<MeshCopy>> {
        let mut copies = Vec::new();
        for box_name in self.boxes()? {
            let box_name = box_name.as_str();
            let Some(text) = self.read(&Self::path(box_name, MirrorPath::Overrides.as_str()))?
            else {
                continue;
            };
            copies.push(MeshCopy {
                box_name: box_name.to_string(),
                text,
                seal: self.read(&Self::path(box_name, Seal::path()))?,
            });
        }
        Ok(copies)
    }

    /// Write this box's copy: the text and its signature file.
    /// # Errors
    /// When hivemind refuses a write or does not answer.
    pub fn publish(&self, copy: &MeshCopy) -> anyhow::Result<()> {
        let seal = copy.seal.as_deref().unwrap_or_default();
        for (file, body) in [
            (MirrorPath::Overrides.as_str(), copy.text.as_str()),
            (Seal::path(), seal),
        ] {
            self.write(&Self::path(&copy.box_name, file), body)?;
        }
        Ok(())
    }

    /// The boxes with a copy in the folder, after gathering it from every
    /// paired box.
    /// # Errors
    /// With `NotUp`, or when hivemind refuses.
    pub fn boxes(&self) -> anyhow::Result<Vec<String>> {
        self.ask(&["share"])?;
        let names = self.ask(&["list", "/"])?.unwrap_or_default();
        Ok(names
            .split(',')
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect())
    }

    /// Write `body` at `path` in the folder. Call [`MeshFolder::boxes`]
    /// first: a write to a folder not yet shared makes it a person's hive.
    /// # Errors
    /// When hivemind refuses a write or does not answer.
    pub fn write(&self, path: &str, body: &str) -> anyhow::Result<()> {
        self.ask(&["write", path, &Self::hex(body.as_bytes())])?;
        Ok(())
    }

    /// The text at `path`, `None` when the folder has nothing there.
    /// # Errors
    /// When hivemind refuses, or the file is not text.
    pub fn read(&self, path: &str) -> anyhow::Result<Option<String>> {
        let Some(hex) = self.ask(&["read", path])? else {
            return Ok(None);
        };
        let bytes = Self::unhex(&hex).context("hivemind answered a read with no hex")?;
        Ok(Some(
            String::from_utf8(bytes).context("a copy that is not text")?,
        ))
    }

    /// One line on the control socket: the command, the folder's id and
    /// key, then `words`. `None` when the answer is that nothing is there.
    fn ask(&self, words: &[&str]) -> anyhow::Result<Option<String>> {
        let (command, rest) = words.split_first().context("an empty command")?;
        let mut line = vec![
            (*command).to_string(),
            self.folder.clone(),
            self.key.clone(),
        ];
        line.extend(rest.iter().map(|w| (*w).to_string()));
        let mut stream = UnixStream::connect(&self.socket).map_err(|e| {
            crate::config_repo::NotUp(format!("hivemind does not answer on its socket ({e})"))
        })?;
        // A gather dials every paired box; each one waits at most a few seconds.
        stream.set_read_timeout(Some(Duration::from_secs(120)))?;
        stream.write_all(format!("{}\n", line.join("\t")).as_bytes())?;
        let mut reply = String::new();
        BufReader::new(stream)
            .read_line(&mut reply)
            .context("reading hivemind's answer")?;
        let reply = reply.trim_end_matches('\n');
        match reply.split_once('\t').unwrap_or((reply, "")) {
            ("ok", rest) => Ok(Some(rest.to_string())),
            ("error", why) if why == Self::nothing_here() => Ok(None),
            ("error", why) => anyhow::bail!("hivemind refused `{command}`: {why}"),
            _ => anyhow::bail!("hivemind answered `{command}` with {reply:?}"),
        }
    }
}
