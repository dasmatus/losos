//! mesh_folder — the mesh configuration mirror as a hivemind folder.
//!
//! Every autoprovision box holds the folder in its losos-hivemind service
//! and gathers every paired box's copy of it over their sealed links. Each
//! box writes only its own copy, `<box>/modules/overrides.nix` beside its
//! signature file, so two boxes never write the same file. Which copy a box
//! takes is the mesh sync's decision (`crate::losos::cmd_mesh_sync`), behind
//! the signature gate of [`crate::mesh_sign`].
//!
//! The folder's key is the same on every box and is no secret: the folder
//! holds what `/etc/nixos` of any mesh box holds, the links between boxes are
//! sealed, and the signatures, not the key, decide what is taken.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Context as _;

use crate::autoprovision::OVERRIDES_PATH;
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
    pub fn sha(&self) -> String {
        let mut bytes = self.text.clone().into_bytes();
        bytes.push(0);
        bytes.extend(self.seal.as_deref().unwrap_or_default().as_bytes());
        MeshFolder::hex(ring::digest::digest(&ring::digest::SHA256, &bytes).as_ref())
    }
}

/// The labels the folder's id and key are derived from.
#[derive(Debug, Clone, Copy)]
enum Label {
    Folder,
    Key,
}

impl Label {
    fn derived(self) -> String {
        let text = match self {
            Label::Folder => "losos mesh configuration folder v1",
            Label::Key => "losos mesh configuration key v1",
        };
        MeshFolder::hex(ring::digest::digest(&ring::digest::SHA256, text.as_bytes()).as_ref())
    }
}

/// The folder in this box's hivemind service, reached on its control socket.
pub struct MeshFolder {
    socket: PathBuf,
}

impl MeshFolder {
    pub fn new(socket: impl Into<PathBuf>) -> Self {
        Self {
            socket: socket.into(),
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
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
    pub fn copies(&self) -> anyhow::Result<Vec<MeshCopy>> {
        self.ask(&["share"])?;
        let names = self.ask(&["list", "/"])?.unwrap_or_default();
        let mut copies = Vec::new();
        for box_name in names.split(',').filter(|n| !n.is_empty()) {
            let Some(text) = self.read(&Self::path(box_name, OVERRIDES_PATH))? else {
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
    pub fn publish(&self, copy: &MeshCopy) -> anyhow::Result<()> {
        let seal = copy.seal.as_deref().unwrap_or_default();
        for (file, body) in [(OVERRIDES_PATH, copy.text.as_str()), (Seal::path(), seal)] {
            let path = Self::path(&copy.box_name, file);
            self.ask(&["write", &path, &Self::hex(body.as_bytes())])?;
        }
        Ok(())
    }

    fn read(&self, path: &str) -> anyhow::Result<Option<String>> {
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
            Label::Folder.derived()[..32].to_string(),
            Label::Key.derived(),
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
