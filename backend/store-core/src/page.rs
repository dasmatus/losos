//! The page a service serves, and the ports that lead to it.

use alloc::{collections::BTreeSet, format, string::String};
use serde_json::{Map, Value};

use crate::{Invalid, ListedService, Start, StoreInstalled};

/// Where the page of a service listens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    /// On this port, and nowhere else.
    Only(u16),
    /// On this port unless `modules/store/image-traits.jq` names another.
    Usually(u16),
    /// Wherever the person who installs it says, if anywhere.
    Asked,
    /// It answers other programs, not a browser.
    None,
}

impl Page {
    /// By the image's own name, whoever published it. Grafana's usual 3000
    /// is taken by LosOS Repos on every box.
    fn of(image: &str) -> Self {
        let name = image.rsplit('/').next().unwrap_or(image);
        match name.split([':', '@']).next().unwrap_or(name) {
            "jellyfin" => Self::Only(8096),
            "home-assistant" => Self::Only(8123),
            "grafana" => Self::Usually(13_000),
            "navidrome" => Self::Usually(4533),
            "node-red" => Self::Usually(1880),
            "prometheus" => Self::Usually(9090),
            "syncthing" => Self::Usually(8384),
            "postgres" | "redis" | "mariadb" | "mysql" => Self::None,
            _ => ListedService::of(image)
                .and_then(|service| service.start().as_ref().map(Self::started))
                .unwrap_or(Self::Asked),
        }
    }

    fn started(start: &Start) -> Self {
        if start.fixed() {
            Self::Only(start.port())
        } else {
            Self::Usually(start.port())
        }
    }
}

/// The ports of this box that installs may get, and the ones they have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ports {
    /// The range opened on the LAN, inclusive.
    open: (u16, u16),
    taken: BTreeSet<u16>,
}

impl Ports {
    /// The range `open`, with the ports of `services` and of the box's apps
    /// (`others`) gone.
    #[must_use]
    pub fn new<'a>(
        open: (u16, u16),
        services: impl IntoIterator<Item = &'a StoreInstalled>,
        others: impl IntoIterator<Item = u16>,
    ) -> Self {
        let taken = services
            .into_iter()
            .flat_map(StoreInstalled::ports)
            .chain(others)
            .collect();
        Self { open, taken }
    }

    /// The settings of a new install of `image`, with the port of its page and
    /// the one that opens it on the LAN. `None` when they stay as they are.
    ///
    /// # Errors
    /// Another app or service has one of the ports, or none is left.
    pub fn give(&mut self, image: &str, values: Option<&Value>) -> Result<Option<Value>, Invalid> {
        let mut values = match values {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(values)) => values.clone(),
            Some(_) => return Ok(None),
        };
        let asked = Self::named(&values, "port");
        let port = match (Page::of(image), asked) {
            (Page::None, _) | (Page::Asked, None) => return Ok(None),
            (Page::Only(port), _) | (Page::Usually(_) | Page::Asked, Some(port)) => port,
            (Page::Usually(first), None) => {
                self.free(first, first.saturating_add(99)).unwrap_or(first)
            }
        };
        self.take(port)?;
        let front = match Self::named(&values, "frontPort") {
            Some(front) => front,
            None => self.free_front()?,
        };
        self.take(front)?;
        values.insert("port".into(), port.into());
        values.insert("frontPort".into(), front.into());
        Ok(Some(Value::Object(values)))
    }

    /// The lowest port on the LAN that nothing has.
    ///
    /// # Errors
    /// None is left.
    pub fn free_front(&self) -> Result<u16, Invalid> {
        self.free(self.open.0, self.open.1).ok_or_else(|| {
            Invalid::new("This box has no room for another app. Remove one first.".into())
        })
    }

    pub(crate) fn named(values: &Map<String, Value>, key: &str) -> Option<u16> {
        u16::try_from(values.get(key)?.as_u64()?).ok()
    }

    fn free(&self, first: u16, last: u16) -> Option<u16> {
        (first..=last).find(|port| !self.taken.contains(port))
    }

    fn take(&mut self, port: u16) -> Result<(), Invalid> {
        if self.taken.insert(port) {
            return Ok(());
        }
        Err(Invalid::new(format!(
            "Another app or service on this box already uses port {port}."
        )))
    }
}

impl StoreInstalled {
    /// The port its page listens on, on the box itself.
    #[must_use]
    pub fn page_port(&self) -> Option<u16> {
        Ports::named(self.values().as_ref()?.as_object()?, "port")
    }

    /// The ports this install has: its page's, and the one on the LAN.
    pub fn ports(&self) -> impl Iterator<Item = u16> + '_ {
        let values = self.values().as_ref().and_then(Value::as_object);
        ["port", "frontPort"]
            .into_iter()
            .filter_map(move |key| Ports::named(values?, key))
    }
}
