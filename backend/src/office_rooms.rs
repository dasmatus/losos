//! Chat rooms of LosOS Office documents.
//!
//! A document's room is made on demand: the first comment, or the first
//! moment two people are in the document together. lososd keeps which room
//! is whose in `office-rooms.json` beside its state, and the room's members
//! are the document's owner and everyone a mesh share gives access to it.
//! The room is encrypted, named after the document, and LosOS Office's
//! account ([`OFFICE_BOT`]) is in it to post the comment events.
//!
//! A comment is a custom Matrix event, [`COMMENT_EVENT`]. Its link is an
//! anchor into the document's marked text: a `#comment-<id>` hash, where
//! `<id>` is the stable id of the `<Comment>` mark. The mark stays in the
//! shared document, so the anchor does not move when other people edit.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Where LosOS Cloud keeps the files whose rooms these are.
#[must_use]
pub fn cloud_root() -> PathBuf {
    std::env::var_os("LOSOS_CLOUD_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/var/lib/losos-cloud"))
}

mod comment;

pub use comment::Comment;

use crate::cloud::collab::store::Perm;
use crate::cloud::mesh::db::Outgoing;

/// The event type a document comment is posted as.
pub const COMMENT_EVENT: &str = "org.losos.office.comment";
/// The account that posts them, made the first time.
pub const OFFICE_BOT: &str = "losos-office";
/// The display name of the account that posts the events.
pub const OFFICE_BOT_NAME: &str = "LosOS Office";

/// Which room lososd made for which document, keyed by cloud file id.
pub struct Rooms {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Rooms {
    #[must_use]
    pub fn from_env() -> Rooms {
        Rooms::at(
            std::env::var_os("LOSOS_OFFICE_ROOMS_FILE")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/var/lib/losos/office-rooms.json")),
        )
    }

    #[must_use]
    pub fn at(path: PathBuf) -> Rooms {
        Rooms {
            path,
            lock: Mutex::new(()),
        }
    }

    fn read(&self) -> BTreeMap<String, String> {
        std::fs::read(&self.path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// The room lososd made for `file_id`.
    pub fn get(&self, file_id: i64) -> Option<String> {
        let _held = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.read().get(&file_id.to_string()).cloned()
    }

    /// Every room lososd made, for a membership sync after access changes.
    pub fn all(&self) -> BTreeMap<i64, String> {
        self.read()
            .into_iter()
            .filter_map(|(id, room)| id.parse::<i64>().ok().map(|id| (id, room)))
            .collect()
    }

    /// Remember the room of `file_id`.
    pub fn set(&self, file_id: i64, room: &str) -> anyhow::Result<()> {
        let _held = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = self.read();
        all.insert(file_id.to_string(), room.to_string());
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&all)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

/// A share that might give someone access to a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareRef {
    pub file_id: i64,
    pub folder: bool,
    pub recipient: String,
    pub perm: Perm,
}

impl From<&Outgoing> for ShareRef {
    fn from(s: &Outgoing) -> Self {
        ShareRef {
            file_id: s.file_id,
            folder: s.folder,
            recipient: s.recipient.clone(),
            perm: s.perm,
        }
    }
}

/// Whether a share covers `file_id`: either it is the shared file, or it is
/// inside a shared folder. This walks parent ids, the same way LosOS Cloud's
/// mesh decides guest access, so a move or a folder at the root still counts.
#[must_use]
pub fn covers(file_id: i64, share: &ShareRef, parent: impl Fn(i64) -> Option<i64>) -> bool {
    if share.perm == Perm::None {
        return false;
    }
    if share.file_id == file_id {
        return true;
    }
    if !share.folder {
        return false;
    }
    let mut at = file_id;
    for _ in 0..64 {
        match parent(at) {
            Some(p) if p == share.file_id => return true,
            Some(p) => at = p,
            None => return false,
        }
    }
    false
}

/// The Matrix IDs who can see a document: its owner and the recipients of
/// every share that covers it. A login of `owner_account` is the box owner;
/// `bob@other.example` is `@bob:other.example`.
#[must_use]
pub fn members(
    owner_id: &str,
    server: &str,
    shares: &[ShareRef],
    file_id: i64,
    parent: impl Fn(i64) -> Option<i64>,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if !owner_id.is_empty() {
        out.insert(owner_id.to_string());
    }
    for share in shares {
        if covers(file_id, share, &parent) {
            let who = crate::repos_rooms::address(
                &share.recipient,
                server,
                crate::app_names::OWNER_ACCOUNT,
                owner_id,
            );
            if !who.is_empty() {
                out.insert(who);
            }
        }
    }
    out
}

/// Read a document's owner, name and path from LosOS Cloud's store, and the
/// shares from the mesh's database. Both are on disk here: lososd does not
/// hold a `Cloud`, and reading is enough to answer who has access.
pub fn access(
    cloud_root: &Path,
    file_id: i64,
    owner_id: &str,
    server: &str,
) -> anyhow::Result<(String, String, BTreeSet<String>)> {
    let store = crate::cloud::store::Store::open(cloud_root)?;
    let entry = store.by_id_any(file_id)?;
    let shares: Vec<ShareRef> = {
        // losos-cloud puts its mesh state in a dot directory first: no
        // login can start with one, so no home can take the name.
        let path = cloud_root.join(".mesh").join("mesh.db");
        if !path.exists() {
            Vec::new()
        } else {
            let db = rusqlite::Connection::open_with_flags(
                &path,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?;
            let mut rows = db.prepare(
                "SELECT file_id, folder, recipient, perm FROM outgoing WHERE owner = ?1 AND state = 'accepted'",
            )?;
            let shares: Vec<ShareRef> = rows
                .query_map([entry.owner.as_str()], |r| {
                    let file_id: i64 = r.get(0)?;
                    let folder: i64 = r.get(1)?;
                    let recipient: String = r.get(2)?;
                    let perm: String = r.get(3)?;
                    Ok(ShareRef {
                        file_id,
                        folder: folder != 0,
                        recipient,
                        perm: match perm.as_str() {
                            "edit" => Perm::Edit,
                            "read" => Perm::Read,
                            _ => Perm::None,
                        },
                    })
                })?
                .filter_map(Result::ok)
                .collect();
            shares
        }
    };
    let parent_of = |id: i64| -> Option<i64> {
        let entry = store.by_id_any(id).ok()?;
        let parent = crate::cloud::store::parent_of(&entry.path)?;
        store.stat(&entry.owner, parent).ok().map(|entry| entry.id)
    };
    let who = members(owner_id, server, &shares, file_id, parent_of);
    Ok((entry.name, entry.path, who))
}

/// A mark id is made in the page and only ever travels in a hash and a
/// prop: keep it to a short, plain name so neither needs more encoding.
#[must_use]
pub fn plain_anchor(anchor: &str) -> bool {
    !anchor.is_empty()
        && anchor.len() <= 80
        && anchor
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_ids_are_plain_names() {
        assert!(plain_anchor("c-01a2b3"));
        assert!(!plain_anchor(""));
        assert!(!plain_anchor("bad id"));
        assert!(!plain_anchor("../42"));
    }

    #[test]
    fn membership_is_the_owner_plus_everyone_with_access_to_the_file() {
        let shares = [
            ShareRef {
                file_id: 42,
                folder: false,
                recipient: "eva@other.example".into(),
                perm: Perm::Edit,
            },
            ShareRef {
                file_id: 42,
                folder: false,
                recipient: "no@other.example".into(),
                perm: Perm::None,
            },
            ShareRef {
                file_id: 7,
                folder: true,
                recipient: "sam@other.example".into(),
                perm: Perm::Read,
            },
            ShareRef {
                file_id: 7,
                folder: true,
                recipient: "gone@other.example".into(),
                perm: Perm::None,
            },
            ShareRef {
                file_id: 9,
                folder: false,
                recipient: "else@other.example".into(),
                perm: Perm::Read,
            },
        ];
        let parents = |id: i64| (id == 42).then_some(7);
        assert_eq!(
            members("@matus:box.example", "box.example", &shares, 42, parents),
            BTreeSet::from([
                "@matus:box.example".into(),
                "@eva:other.example".into(),
                "@sam:other.example".into()
            ])
        );
        // Revoking a share removes the person from the room's membership.
        let after = shares[..2].to_vec();
        assert_eq!(
            members("@matus:box.example", "box.example", &after, 42, parents),
            BTreeSet::from(["@matus:box.example".into(), "@eva:other.example".into()])
        );
    }

    #[test]
    fn a_folder_share_covers_its_descendants_by_id_not_by_name() {
        let share = ShareRef {
            file_id: 7,
            folder: true,
            recipient: "sam@other.example".into(),
            perm: Perm::Read,
        };
        let parents = |id: i64| match id {
            42 => Some(7),
            43 => Some(8),
            _ => None,
        };
        assert!(covers(42, &share, parents));
        assert!(!covers(43, &share, parents));
        assert!(covers(7, &share, parents), "the folder itself is covered");
    }

    #[test]
    fn rooms_remember_one_room_per_document() {
        let dir = tempfile::tempdir().unwrap();
        let rooms = Rooms::at(dir.path().join("office-rooms.json"));
        assert_eq!(rooms.get(42), None);
        rooms.set(42, "!a:box.example").unwrap();
        rooms.set(7, "!b:box.example").unwrap();
        assert_eq!(rooms.get(42).as_deref(), Some("!a:box.example"));
        assert_eq!(rooms.get(7).as_deref(), Some("!b:box.example"));
        assert_eq!(rooms.all().len(), 2);
        assert_eq!(
            rooms.all().get(&42).map(String::as_str),
            Some("!a:box.example")
        );
    }
}
