//! The devices LosOS Chat's pages hold: they keep needing a LosOS Login
//! session, where another Matrix app's devices need only their token.

use std::collections::BTreeSet;

use super::{lock, Inner, Owner};

impl Inner {
    /// Note a device a LosOS Chat page holds, on disk when the box keeps
    /// the list there.
    pub(super) fn keep_page_device(&self, user_id: &str, device_id: &str) {
        let key = format!("{user_id}\n{device_id}");
        let mut devices = lock(&self.page_devices);
        let set = devices.get_or_insert_with(|| self.read_page_devices());
        if !set.insert(key) {
            return;
        }
        if let Some(path) = &self.config.page_devices {
            let list: Vec<&String> = set.iter().collect();
            let written = serde_json::to_vec(&list)
                .map_err(std::io::Error::other)
                .and_then(|bytes| {
                    let tmp = path.with_extension("tmp");
                    std::fs::write(&tmp, bytes)?;
                    std::fs::rename(&tmp, path)
                });
            if let Err(e) = written {
                tracing::warn!(error = %e, path = %path.display(), "chat page devices not kept");
            }
        }
    }

    pub(super) fn is_page_device(&self, owner: &Owner) -> bool {
        let key = format!("{}\n{}", owner.user_id, owner.device_id);
        let mut devices = lock(&self.page_devices);
        devices
            .get_or_insert_with(|| self.read_page_devices())
            .contains(&key)
    }

    fn read_page_devices(&self) -> BTreeSet<String> {
        self.config
            .page_devices
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice::<BTreeSet<String>>(&bytes).ok())
            .unwrap_or_default()
    }
}
