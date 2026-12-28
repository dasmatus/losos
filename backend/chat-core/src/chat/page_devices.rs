//! The devices LosOS Chat's pages hold: they keep needing a LosOS Login
//! session, where another Matrix app's devices need only their token.
//! The list fails closed: until it is on disk, every device is a page's.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{ChatError, Owner, Service};

/// The devices pages hold, `user\ndevice` each, as kept on disk.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DeviceList(BTreeSet<String>);

impl DeviceList {
    /// Add a device, and say whether it is new.
    pub fn insert(&mut self, owner: &Owner) -> bool {
        self.0.insert(Self::key(owner))
    }

    fn key(owner: &Owner) -> String {
        format!("{}\n{}", owner.user_id(), owner.device_id())
    }
}

/// What lososd knows of the devices pages hold.
#[derive(Debug)]
pub enum PageDevices {
    /// The list, as kept on disk.
    Listed(DeviceList),
    /// No list on disk yet (a box from before single sign-on), or one that
    /// does not read: every device counts as a page's until the devices
    /// there are have been listed.
    NotListed,
}

impl PageDevices {
    /// Whether the device is a page's.
    #[must_use]
    pub fn holds(&self, owner: &Owner) -> bool {
        match self {
            PageDevices::Listed(list) => list.0.contains(&DeviceList::key(owner)),
            PageDevices::NotListed => true,
        }
    }
}

impl Service<'_> {
    /// Every device the people `names` hold now.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or fails.
    pub fn devices_of_all(
        &self,
        names: impl Iterator<Item = String>,
    ) -> Result<DeviceList, ChatError> {
        let mut list = DeviceList::default();
        for name in names {
            let user_id = self.user_id(&name);
            for device_id in self.devices_of(&user_id)? {
                let user_id = user_id.clone();
                list.insert(&Owner::new(user_id, device_id));
            }
        }
        Ok(list)
    }

    /// The devices the homeserver has for someone, asked as them. Someone
    /// with no account has none.
    fn devices_of(&self, user_id: &str) -> Result<Vec<String>, ChatError> {
        let answer = self.call_as(user_id, "GET", "/_matrix/client/v3/devices", None)?;
        if answer.status() >= 500 {
            return Err(answer.refusal());
        }
        let listed = answer.body().get("devices").and_then(Value::as_array);
        Ok(listed
            .filter(|_| answer.status() == 200)
            .into_iter()
            .flatten()
            .filter_map(|device| device.get("device_id").and_then(Value::as_str))
            .map(Into::into)
            .collect())
    }
}

#[cfg(test)]
mod tests;
