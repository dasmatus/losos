//! The devices LosOS Chat's pages hold: they keep needing a LosOS Login
//! session, where another Matrix app's devices need only their token.
//! The list fails closed: until it is on disk, every device is a page's.

use std::collections::BTreeSet;

use serde_json::Value;

use super::{encode, lock, ChatError, Inner, Owner};

/// What lososd knows of the devices pages hold.
pub(super) enum PageDevices {
    /// The devices pages hold, as kept on disk.
    Listed(BTreeSet<String>),
    /// No list on disk yet (a box from before single sign-on), or one that
    /// does not read: every device counts as a page's until
    /// [`Inner::list_page_devices`] has listed the devices there are.
    NotListed,
}

impl Inner {
    /// Note a device a LosOS Chat page holds. An error when the list could
    /// not be kept, so the device is never mistaken for another app's.
    pub(super) fn keep_page_device(&self, user_id: &str, device_id: &str) -> Result<(), ChatError> {
        let mut devices = lock(&self.page_devices);
        let known = devices.get_or_insert_with(|| self.read_page_devices());
        // Not listed yet: the listing takes in every device there is, this one too.
        let PageDevices::Listed(set) = known else {
            return Ok(());
        };
        if set.insert(Self::page_key(user_id, device_id)) {
            self.write_page_devices(set)?;
        }
        Ok(())
    }

    pub(super) fn is_page_device(&self, owner: &Owner) -> bool {
        let mut devices = lock(&self.page_devices);
        match devices.get_or_insert_with(|| self.read_page_devices()) {
            PageDevices::Listed(set) => {
                set.contains(&Self::page_key(&owner.user_id, &owner.device_id))
            }
            PageDevices::NotListed => true,
        }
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
        let mut devices = lock(&self.page_devices);
        if let PageDevices::Listed(_) = devices.get_or_insert_with(|| self.read_page_devices()) {
            return Ok(());
        }
        let token = self.as_token()?;
        let everyone = people.list().map_err(|_| ChatError::NotUp)?;
        let mut set = BTreeSet::new();
        for person in everyone {
            let user_id = format!("@{}:{}", person.name, self.config.server_name);
            for device in self.devices_of(&token, &user_id)? {
                set.insert(Self::page_key(&user_id, &device));
            }
        }
        self.write_page_devices(&set)?;
        *devices = Some(PageDevices::Listed(set));
        Ok(())
    }

    /// The devices the homeserver has for someone, asked as them through
    /// the application service. Someone with no account has none.
    fn devices_of(&self, token: &str, user_id: &str) -> Result<Vec<String>, ChatError> {
        let path = format!("/_matrix/client/v3/devices?user_id={}", encode(user_id));
        let answer = self.homeserver.call("GET", &path, token, None)?;
        if answer.status >= 500 {
            return Err(ChatError::Homeserver {
                status: answer.status,
                errcode: answer.errcode(),
            });
        }
        let listed = answer.body.get("devices").and_then(Value::as_array);
        Ok(listed
            .filter(|_| answer.status == 200)
            .into_iter()
            .flatten()
            .filter_map(|d| {
                d.get("device_id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .collect())
    }

    fn page_key(user_id: &str, device_id: &str) -> String {
        format!("{user_id}\n{device_id}")
    }

    fn read_page_devices(&self) -> PageDevices {
        let Some(path) = &self.config.page_devices else {
            return PageDevices::Listed(BTreeSet::new());
        };
        let read = std::fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<BTreeSet<String>>(&bytes).map_err(|e| e.to_string())
            });
        match read {
            Ok(set) => PageDevices::Listed(set),
            Err(error) => {
                if path.exists() {
                    tracing::error!(%error, path = %path.display(), "chat page devices unreadable: listing them again");
                }
                PageDevices::NotListed
            }
        }
    }

    fn write_page_devices(&self, set: &BTreeSet<String>) -> Result<(), ChatError> {
        let Some(path) = &self.config.page_devices else {
            return Ok(());
        };
        let list: Vec<&String> = set.iter().collect();
        let written = serde_json::to_vec(&list)
            .map_err(std::io::Error::other)
            .and_then(|bytes| {
                let tmp = path.with_extension("tmp");
                std::fs::write(&tmp, bytes)?;
                std::fs::rename(&tmp, path)
            });
        written.map_err(|e| {
            tracing::warn!(error = %e, path = %path.display(), "chat page devices not kept");
            ChatError::NotUp
        })
    }
}
