//! The list of the devices LosOS Chat's pages hold, on disk.

use losos_people_core::person::Listed;
use std::path::Path;

use losos_chat_core::chat::DeviceList;

use super::{ChatError, Inner, Owner, PageDevices};

impl Inner {
    /// Note a device a LosOS Chat page holds. An error when the list could
    /// not be kept, so the device is never mistaken for another app's.
    pub(super) fn keep_page_device(&self, owner: &Owner) -> Result<(), ChatError> {
        let mut devices = Self::lock(&self.page_devices);
        let known = devices.get_or_insert_with(|| self.read_page_devices());
        // Not listed yet: the listing takes in every device there is, this one too.
        let PageDevices::Listed(list) = known else {
            return Ok(());
        };
        if list.insert(owner) {
            self.write_page_devices(list)?;
        }
        Ok(())
    }

    pub(super) fn is_page_device(&self, owner: &Owner) -> bool {
        let mut devices = Self::lock(&self.page_devices);
        devices
            .get_or_insert_with(|| self.read_page_devices())
            .holds(owner)
    }

    /// Before the first single sign-on: every device the people on the box
    /// hold now was signed in by a LosOS Chat page, since no other app
    /// could sign in before. List them all and keep the list on disk.
    pub(super) fn list_page_devices(
        &self,
        people: &crate::people::People,
    ) -> Result<(), ChatError> {
        // The lock stays held over one homeserver call per person. That is
        // on purpose: it runs once, before the first sign-on, and nothing may
        // judge a device until the list is complete.
        let mut devices = Self::lock(&self.page_devices);
        if let PageDevices::Listed(_) = devices.get_or_insert_with(|| self.read_page_devices()) {
            return Ok(());
        }
        let service = self.service()?;
        let everyone = people.list().map_err(|_| ChatError::NotUp)?;
        let list = service.devices_of_all(everyone.into_iter().map(Listed::into_name))?;
        self.write_page_devices(&list)?;
        *devices = Some(PageDevices::Listed(list));
        Ok(())
    }

    fn read_page_devices(&self) -> PageDevices {
        let Some(path) = self.config.page_devices() else {
            return PageDevices::Listed(DeviceList::default());
        };
        let read = std::fs::read(path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|error| error.to_string()));
        match read {
            Ok(list) => PageDevices::Listed(list),
            Err(error) => {
                if path.exists() {
                    tracing::error!(%error, path = %path.display(), "chat page devices unreadable: listing them again");
                }
                PageDevices::NotListed
            }
        }
    }

    fn write_page_devices(&self, list: &DeviceList) -> Result<(), ChatError> {
        let Some(path) = self.config.page_devices() else {
            return Ok(());
        };
        Self::replace(path, list).map_err(|error| {
            tracing::warn!(%error, path = %path.display(), "chat page devices not kept");
            ChatError::NotUp
        })
    }

    /// Write the list beside `path` and put it in its place.
    fn replace(path: &Path, list: &DeviceList) -> std::io::Result<()> {
        let bytes = serde_json::to_vec(list).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, path)
    }
}
