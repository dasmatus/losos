//! A bundle read as a store: an index in memory, the objects in the file.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufReader;
use std::os::unix::fs::FileExt;
use std::path::Path;

use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use speedrun_core::store::Store;
use speedrun_core::Error;

use crate::error::{Fail, Result};
use crate::http::{Pack, Packed};

#[derive(losos_fields::Fields)]
#[fields(copy(root))]
pub(super) struct BundleStore {
    file: File,
    index: BTreeMap<ObjectId, Packed>,
    /// The tree the bundle is of.
    root: ObjectId,
}

impl BundleStore {
    /// Read `path` through once, checking every object's hash.
    pub(super) fn open(path: &Path) -> Result<BundleStore> {
        let file = File::open(path)?;
        let mut index = BTreeMap::new();
        let mut root = None;
        let mut input = BufReader::with_capacity(1 << 20, &file);
        Pack::each(&mut input, |id, place, raw| {
            if ObjectId::from_bytes(raw) != id {
                let why = format!("object {} is damaged", id.short());
                return Err(Fail::new("speedrun::bundle", why));
            }
            root.get_or_insert(id);
            index.insert(id, place);
            Ok(())
        })?;
        let Some(root) = root else {
            return Err(Fail::new("speedrun::bundle", "the bundle is empty"));
        };
        Ok(BundleStore { file, index, root })
    }
}

impl Store for BundleStore {
    fn get(&mut self, id: &ObjectId) -> speedrun_core::Result<Option<Object>> {
        let Some(place) = self.index.get(id) else {
            return Ok(None);
        };
        let mut raw = vec![0; place.len()];
        self.file
            .read_exact_at(&mut raw, place.offset())
            .map_err(|error| Error::Io(error.to_string()))?;
        Object::decode(&raw).map(Some)
    }

    fn has(&mut self, id: &ObjectId) -> speedrun_core::Result<bool> {
        Ok(self.index.contains_key(id))
    }

    fn put(&mut self, _object: &Object) -> speedrun_core::Result<ObjectId> {
        Err(Error::Io("a bundle is read only".into()))
    }
}
