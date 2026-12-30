//! `mesh_folder`: the mesh configuration mirror as a hivemind folder. Each
//! box writes only its own copy, `<box>/modules/overrides.nix` and its
//! signature, and gathers every paired box's; which copy it takes is the
//! mesh sync's call (`crate::losos::cmd_mesh_sync`, `crate::mesh_sign`).
//! This is the socket; what is said on it is `losos_mesh_core::folder`.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Context as _;
use losos_mesh_core::folder::{Answer, Carried, FolderKeys, Word};
pub use losos_mesh_core::MeshCopy;

use crate::autoprovision::MirrorPath;
use crate::mesh_sign::Seal;

/// A folder in this box's hivemind service, reached on its control socket.
/// [`MeshFolder::new`] is the configuration mirror's; the Swarm's join
/// folder has its own.
pub struct MeshFolder {
    socket: PathBuf,
    keys: FolderKeys,
}

impl MeshFolder {
    pub fn new(socket: impl Into<PathBuf>) -> Self {
        Self {
            socket: socket.into(),
            keys: FolderKeys::configuration(),
        }
    }

    /// The folder whose id and key are the SHA-256 of these two labels.
    pub fn named(socket: impl Into<PathBuf>, folder: &str, key: &str) -> Self {
        Self {
            socket: socket.into(),
            keys: FolderKeys::named(folder, key),
        }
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
            copies.push(
                MeshCopy::build()
                    .box_name(box_name.to_string())
                    .text(text)
                    .seal(self.read(&Self::path(box_name, Seal::path()))?)
                    .done(),
            );
        }
        Ok(copies)
    }

    /// Write this box's copy: the text and its signature file.
    /// # Errors
    /// When hivemind refuses a write or does not answer.
    pub fn publish(&self, copy: &MeshCopy) -> anyhow::Result<()> {
        let seal = copy.seal().as_deref().unwrap_or_default();
        for (file, body) in [
            (MirrorPath::Overrides.as_str(), copy.text().as_str()),
            (Seal::path(), seal),
        ] {
            self.write(&Self::path(copy.box_name(), file), body)?;
        }
        Ok(())
    }

    /// The boxes with a copy in the folder, after gathering it from every
    /// paired box.
    /// # Errors
    /// With `NotUp`, or when hivemind refuses.
    pub fn boxes(&self) -> anyhow::Result<Vec<String>> {
        self.ask("share", &[])?;
        Ok(match self.ask("list", &["/"])? {
            Answer::Done(listed) => Answer::names(&listed),
            Answer::Missing => Vec::new(),
        })
    }

    /// Write `body` at `path` in the folder. Call [`MeshFolder::boxes`]
    /// first: a write to a folder not yet shared makes it a person's hive.
    /// # Errors
    /// When hivemind refuses a write or does not answer.
    pub fn write(&self, path: &str, body: &str) -> anyhow::Result<()> {
        self.ask("write", &[path, &Carried::pack(body.as_bytes())])?;
        Ok(())
    }

    /// The text at `path`, `None` when the folder has nothing there.
    /// # Errors
    /// When hivemind refuses, or the file is not text.
    pub fn read(&self, path: &str) -> anyhow::Result<Option<String>> {
        let Answer::Done(hex) = self.ask("read", &[path])? else {
            return Ok(None);
        };
        let bytes = Carried::unpack(&hex).context("hivemind answered a read with no hex")?;
        Ok(Some(
            String::from_utf8(bytes).context("a copy that is not text")?,
        ))
    }

    /// Have hivemind tell every paired box that asks `text`, as this box's
    /// own word about the folder.
    /// # Errors
    /// When hivemind refuses or does not answer.
    pub fn say(&self, text: &str) -> anyhow::Result<()> {
        let body = Carried::pack(text.as_bytes());
        self.send("say", &self.keys.topic_line("say", &[&body]))?;
        Ok(())
    }

    /// What every paired box that answers says itself about the folder.
    /// # Errors
    /// When hivemind refuses or does not answer.
    pub fn hear(&self) -> anyhow::Result<Vec<Word>> {
        Ok(
            match self.send("hear", &self.keys.topic_line("hear", &[]))? {
                Answer::Done(heard) => Word::all(&heard),
                Answer::Missing => Vec::new(),
            },
        )
    }

    /// One command about the folder, and what hivemind answered.
    fn ask(&self, command: &str, words: &[&str]) -> anyhow::Result<Answer> {
        self.send(command, &self.keys.line(command, words))
    }

    /// One line on the control socket, and what hivemind answered.
    fn send(&self, command: &str, line: &str) -> anyhow::Result<Answer> {
        let mut stream = UnixStream::connect(&self.socket).map_err(|e| {
            crate::config_repo::NotUp::new(format!("hivemind does not answer on its socket ({e})"))
        })?;
        // A gather dials every paired box; each one waits at most a few seconds.
        stream.set_read_timeout(Some(Duration::from_secs(120)))?;
        stream.write_all(line.as_bytes())?;
        let mut reply = String::new();
        BufReader::new(stream)
            .read_line(&mut reply)
            .context("reading hivemind's answer")?;
        Ok(Answer::read(command, &reply)?)
    }
}
