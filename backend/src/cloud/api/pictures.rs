//! The pictures of a diagram that is being packed.

use crate::cloud::store::clean_path;
use crate::cloud::Cloud;
use crate::office::archive::{
    is_packed, pack_plain, unpack, ArchiveError, Kind, Package, MAX_MEDIA, MAX_PACKED,
};
use losos_office_core::package::MemberName;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Where the pictures a diagram names are read from: the ones the page
/// sent, the packed diagram `from`, then the person's own LosOS Cloud.
#[derive(losos_fields::Fields)]
#[fields(with(sent))]
pub(super) struct Pictures {
    cloud: Arc<Cloud>,
    login: String,
    from: Option<String>,
    sent: BTreeMap<String, Vec<u8>>,
}

impl Pictures {
    pub(super) fn new(cloud: Arc<Cloud>, login: String, from: Option<String>) -> Self {
        Self {
            cloud,
            login,
            from,
            sent: BTreeMap::new(),
        }
    }

    /// The diagram `document`, called `stem`, packed with its pictures. One
    /// that cannot be read stays named as it was.
    pub(super) fn pack(&self, stem: &str, document: &str) -> Result<Vec<u8>, ArchiveError> {
        let before = self.before();
        pack_plain(Kind::Canvas, stem, document, &mut |source| {
            self.read(before.as_ref(), source)
        })
    }

    fn before(&self) -> Option<Package> {
        let path = clean_path(self.from.as_deref()?).ok()?;
        if !is_packed(&path) {
            return None;
        }
        unpack(&self.file(&path, MAX_PACKED as u64)?).ok()
    }

    fn read(&self, before: Option<&Package>, source: &str) -> Option<Vec<u8>> {
        let inside = source
            .strip_prefix(MemberName::media_prefix())
            .and_then(|name| {
                let sent = self.sent.get(name);
                let kept = || before?.media().iter().find(|(own, _)| own == name);
                sent.or_else(|| kept().map(|(_, bytes)| bytes)).cloned()
            });
        inside.or_else(|| self.file(&clean_path(source).ok()?, MAX_MEDIA))
    }

    /// The person's own file at `path`, when it has at most `most` bytes.
    fn file(&self, path: &str, most: u64) -> Option<Vec<u8>> {
        let store = &self.cloud.store;
        let entry = store.stat(&self.login, path).ok()?;
        if entry.dir() || entry.size() > most {
            return None;
        }
        store.read_bytes(&self.login, path).ok()
    }
}
