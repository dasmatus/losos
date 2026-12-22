//! What a virtual machine order may ask for, checked before it is taken.

use super::{Kind, Market, MarketError, MarketState, NewOrder};
use crate::action::Action;
use crate::vms::{self, VmOrder};

impl Market {
    /// The machine settings, when this edge runs machines.
    #[must_use]
    pub fn vm_opts(&self) -> Option<&vms::VmOpts> {
        self.opts.vms.as_ref()
    }

    /// The domain machines are published under, when it is set.
    #[must_use]
    pub fn vm_domain(&self) -> Option<&str> {
        self.opts.vms.as_ref().and_then(|v| v.domain.as_deref())
    }

    /// The image catalogue, read per call like the hardware catalogue.
    ///
    /// # Errors
    /// [`MarketError::Unconfigured`] when the edge runs no machines or its
    /// catalogue file does not load.
    pub fn vm_catalogue(&self) -> Result<vms::Catalogue, MarketError> {
        let opts = self.opts.vms.as_ref().ok_or(MarketError::Unconfigured)?;
        vms::Catalogue::load(opts.catalogue.as_deref()).map_err(|e| {
            tracing::error!(target: Action::Market.target(), "virtual machine catalogue: {e}");
            MarketError::Unconfigured
        })
    }

    /// The machine half of a new order, checked: `None` for any other kind,
    /// which may not carry machine fields.
    pub(super) fn vm_order_of(
        &self,
        state: &MarketState,
        buyer: &str,
        kind: Kind,
        new: &NewOrder,
    ) -> Result<Option<VmOrder>, MarketError> {
        if kind != Kind::Vm {
            if new.image.is_some() || new.name.is_some() || new.user_data.is_some() {
                return Err(MarketError::Invalid(
                    "an image, a name and cloud-init belong on virtual machine orders only",
                ));
            }
            return Ok(None);
        }
        // An edge that stopped running machines has nothing to sell.
        if self.opts.vms.is_none() {
            return Err(MarketError::NotFound);
        }
        if new.quantity > vms::MAX_REPLICAS {
            return Err(MarketError::Invalid("at most 10 replicas in one order"));
        }
        let image = new
            .image
            .as_deref()
            .ok_or(MarketError::Invalid("pick an image for the machine"))?;
        let name = new
            .name
            .as_deref()
            .ok_or(MarketError::Invalid("give the machine a name"))?;
        if !vms::display_name_ok(name) {
            return Err(MarketError::Invalid(
                "a machine's name is 1 to 40 printable characters",
            ));
        }
        if let Some(user_data) = &new.user_data {
            vms::check_user_data(user_data)?;
        }
        let known = if image.starts_with("upl_") {
            state
                .uploads
                .get(image)
                .is_some_and(|u| u.owner == buyer && u.stored())
        } else {
            self.vm_catalogue()?.image(image).is_some()
        };
        if !known {
            return Err(MarketError::Invalid("no such image"));
        }
        Ok(Some(VmOrder {
            image: image.to_string(),
            name: name.to_string(),
            user_data: new.user_data.clone(),
            created: false,
            halted: false,
            places: Vec::new(),
        }))
    }
}
