//! The Compose file an administrator gave a service in place of the Store's.

use alloc::string::String;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Ports, StoreInstalled};

/// What the record says of it. The file itself lies beside the records; its
/// revision here is what tells the sync worker that it changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(revision))]
pub struct OwnCompose {
    revision: String,
    /// The port of the page in the Store's version, to go back to.
    #[serde(
        default,
        rename = "storesPort",
        skip_serializing_if = "Option::is_none"
    )]
    stores_port: Option<u16>,
}

impl StoreInstalled {
    /// Run the service from its own Compose file from now on, with its page
    /// on `port`. A page it did not have before is opened on `front`.
    pub fn give_compose(&mut self, revision: String, port: Option<u16>, front: Option<u16>) {
        let stores_port = match self.compose() {
            Some(own) => own.stores_port,
            None => self.page_port(),
        };
        self.set_compose(Some(OwnCompose {
            revision,
            stores_port,
        }));
        self.set_page(port, front);
    }

    /// Run the service as the Store has it again.
    pub fn take_compose(&mut self) {
        let stores_port = self.compose().as_ref().and_then(|own| own.stores_port);
        self.set_compose(None);
        self.set_page(stores_port, None);
    }

    /// Whether it has a port on the LAN for its page.
    #[must_use]
    pub fn has_front(&self) -> bool {
        self.settings()
            .is_some_and(|values| Ports::named(values, "frontPort").is_some())
    }

    fn settings(&self) -> Option<&Map<String, Value>> {
        self.values().as_ref()?.as_object()
    }

    fn set_page(&mut self, port: Option<u16>, front: Option<u16>) {
        let mut values = self.settings().cloned().unwrap_or_default();
        match port {
            Some(port) => values.insert("port".into(), port.into()),
            None => values.remove("port"),
        };
        if let (Some(_), Some(front), false) = (port, front, self.has_front()) {
            values.insert("frontPort".into(), front.into());
        }
        self.set_values(Some(Value::Object(values)));
    }
}

#[cfg(test)]
mod tests;
