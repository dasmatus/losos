//! The page of a store service: the ports it gets when it is installed, and
//! for the services an older build installed without any.

use super::{Invalid, Ports, StoreInstalled, StoreKind};
use crate::apps::Record;
use crate::io_backend::IoLosos;
use crate::losos::Losos;

/// The pages of the store's services.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pages;

impl Pages {
    /// The ports still free beside `services` and the box's apps; `None`
    /// on a box that opens none on the LAN.
    fn ports<L: Losos + ?Sized>(
        losos: &mut L,
        services: &[StoreInstalled],
    ) -> anyhow::Result<Option<Ports>> {
        let Some(config) = losos.apps_config() else {
            return Ok(None);
        };
        let apps = losos.load_app_records()?;
        let theirs = apps.iter().flat_map(Record::ports);
        Ok(Some(Ports::new(config.open_ports(), services, theirs)))
    }

    /// Give `record` its page's ports, when it is a service with a page.
    ///
    /// # Errors
    /// A port it needs is taken, or the box's apps cannot be read.
    pub(super) fn open<L: Losos + ?Sized>(
        losos: &mut L,
        services: &[StoreInstalled],
        record: &mut StoreInstalled,
    ) -> anyhow::Result<()> {
        if record.kind() == StoreKind::Service {
            if let Some(mut ports) = Self::ports(losos, services)? {
                Self::fill(&mut ports, record)?;
            }
        }
        Ok(())
    }

    /// Whether `record` got ports it did not have.
    fn fill(ports: &mut Ports, record: &mut StoreInstalled) -> Result<bool, Invalid> {
        let image = record.package().as_deref().unwrap_or_default();
        let Some(values) = ports.give(image, record.values().as_ref())? else {
            return Ok(false);
        };
        record.set_values(Some(values));
        Ok(true)
    }

    /// Give a page to every service that was installed without one. A
    /// service whose port is taken stays as it is.
    ///
    /// # Errors
    /// The records cannot be read or written.
    pub fn catch_up<L: Losos + ?Sized>(losos: &mut L) -> anyhow::Result<()> {
        let mut state = losos.load_store()?;
        let Some(mut ports) = Self::ports(losos, state.installed())? else {
            return Ok(());
        };
        let mut opened = Vec::new();
        for record in state.installed_mut() {
            let bare = record.kind() == StoreKind::Service && record.ports().next().is_none();
            if bare && Self::fill(&mut ports, record).unwrap_or(false) {
                opened.push(record.clone());
            }
        }
        if !opened.is_empty() {
            losos.save_store(&state)?;
        }
        opened
            .iter()
            .try_for_each(|record| losos.save_installed(record))
    }

    /// [`Self::catch_up`] once, as lososd starts.
    pub fn start(backend: &IoLosos) {
        if let Err(error) = backend.serialized(Self::catch_up) {
            tracing::warn!(%error, "the store's older services were not given a page");
        }
    }
}
