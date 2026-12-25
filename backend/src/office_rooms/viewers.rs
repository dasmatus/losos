//! Who may see a document. LosOS Cloud's own user looks it up in Cloud's
//! tables, one connection at a time (`losos-cloud viewers` behind the socket
//! in `modules/cloud-viewers.nix`). lososd, which is root, asks there and
//! opens none of Cloud's files.

use crate::cloud::store::Store;
use crate::cloud::tables::Tables;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// Which document lososd asks about.
#[derive(Debug, Serialize, Deserialize)]
struct Question {
    file: i64,
}

/// What came of a question.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Answer {
    Found(Viewers),
    Failed(String),
}

/// A document, and whom its owner's accepted shares let in.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Viewers {
    name: String,
    /// `eva@other.example`, or a login of this box.
    recipients: BTreeSet<String>,
}

/// An accepted share of a file or a folder.
struct Share {
    file: i64,
    folder: bool,
    recipient: String,
}

impl Share {
    /// Whether `file` is what is shared, or lies in the shared folder. It
    /// walks parent ids, as Cloud's mesh does for a guest, so a folder that
    /// was moved or has a namesake is judged right.
    fn covers(&self, file: i64, parent: impl Fn(i64) -> Option<i64>) -> bool {
        self.file == file
            || self.folder
                && std::iter::successors(Some(file), |at| parent(*at))
                    .take(65)
                    .any(|at| at == self.file)
    }
}

impl Viewers {
    /// Read them from the tables under `root`, as the user who owns those.
    /// # Errors
    /// No such document, or tables that cannot be read.
    pub fn look_up(root: &Path, file: i64) -> anyhow::Result<Self> {
        let store = Store::read(root)?;
        let entry = store.by_id_any(file)?;
        let parent = |id: i64| {
            let child = store.by_id_any(id).ok()?;
            let folder = crate::cloud::store::parent_of(child.path())?;
            store
                .stat(child.owner(), folder)
                .ok()
                .map(|found| found.id())
        };
        // A dot folder: no login starts with one, so no home takes its name.
        let mesh = root.join(".mesh").join("mesh.db");
        let shares = if mesh.exists() {
            Self::accepted(&mesh, entry.owner())?
        } else {
            Vec::new()
        };
        Ok(Self {
            name: entry.name().clone(),
            recipients: shares
                .into_iter()
                .filter(|share| share.covers(file, parent))
                .map(|share| share.recipient)
                .collect(),
        })
    }

    fn accepted(mesh: &Path, owner: &str) -> losos_db::Result<Vec<Share>> {
        Tables::read(mesh)?
            .prepare(
                "SELECT file_id, folder, recipient FROM outgoing
                 WHERE owner = ?1 AND state = 'accepted' AND perm IN ('read', 'edit')",
            )?
            .query_map([owner], |row| {
                Ok(Share {
                    file: row.get(0)?,
                    folder: row.get(1)?,
                    recipient: row.get(2)?,
                })
            })?
            .collect()
    }

    /// Answer the one question on `input`.
    /// # Errors
    /// A question that cannot be read, or an answer that cannot be sent.
    pub fn answer(root: &Path, input: impl BufRead, mut output: impl Write) -> anyhow::Result<()> {
        let mut line = String::new();
        input.take(1024).read_line(&mut line)?;
        let question: Question = serde_json::from_str(&line)?;
        let answer = match Self::look_up(root, question.file) {
            Ok(found) => Answer::Found(found),
            Err(error) => Answer::Failed(error.to_string()),
        };
        writeln!(output, "{}", serde_json::to_string(&answer)?)?;
        Ok(())
    }

    /// Ask behind `socket` about `file`.
    /// # Errors
    /// Nobody answers there, or no such document.
    pub fn ask(socket: &Path, file: i64) -> anyhow::Result<Self> {
        let mut stream = UnixStream::connect(socket)?;
        let wait = Some(Duration::from_secs(30));
        stream.set_read_timeout(wait)?;
        stream.set_write_timeout(wait)?;
        writeln!(stream, "{}", serde_json::to_string(&Question { file })?)?;
        let mut line = String::new();
        BufReader::new(stream.take(1 << 20)).read_line(&mut line)?;
        match serde_json::from_str(&line)? {
            Answer::Found(viewers) => Ok(viewers),
            Answer::Failed(why) => Err(anyhow::Error::msg(why)),
        }
    }

    /// The document's name.
    #[must_use]
    pub fn into_name(self) -> String {
        self.name
    }

    /// Their Matrix ids with the owner's, `eva@other.example` being
    /// `@eva:other.example`.
    #[must_use]
    pub fn ids(&self, owner: &str, server: &str) -> BTreeSet<String> {
        let account = crate::app_names::OWNER_ACCOUNT;
        std::iter::once(owner.to_owned())
            .chain(self.recipients.iter().map(|who| {
                losos_forge_core::rooms::RoomNames::address(who, server, account, owner)
            }))
            .filter(|id| !id.is_empty())
            .collect()
    }
}

#[cfg(test)]
mod tests;
