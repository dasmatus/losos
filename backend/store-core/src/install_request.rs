//! `POST /api/store/install`, read from its document.

use alloc::string::String;
use losos_apps_core::RunAs;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{values::Values, Accounts, AdminAct, Forbidden, Invalid, StoreItem, StoreKind, Text};

/// Where an install lands. Mirrors the UI's `StoreInstallTarget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallTarget {
    Assistant,
    Box,
}

impl InstallTarget {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Assistant => "assistant",
            Self::Box => "box",
        }
    }
}

/// `POST /api/store/install`, parsed and validated.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(item_id, assistant_slug, values), copy(target, run_as), build)]
pub struct InstallRequest {
    item_id: String,
    target: InstallTarget,
    assistant_slug: Option<String>,
    values: Option<Value>,
    /// The account a service runs as (`runAs`); nothing is the owner's.
    run_as: Option<RunAs>,
}

impl InstallRequest {
    /// # Errors
    /// With [`Invalid`] when a field is missing or wrong.
    pub fn parse(doc: &Value) -> Result<Self, Invalid> {
        let item_id = Text::id_field(doc, "itemId")?;
        let target = match Text::field(doc, "target").as_deref() {
            Some("assistant") => InstallTarget::Assistant,
            Some("box") => InstallTarget::Box,
            _ => return Err(Invalid::new("target must be assistant or box".into())),
        };
        let assistant_slug = match Text::field(doc, "assistantSlug") {
            Some(raw) => Some(Text::slug(&raw)?),
            None if target == InstallTarget::Assistant => {
                return Err(Invalid::new(
                    "an assistant install needs assistantSlug".into(),
                ))
            }
            None => None,
        };
        let values = match doc.get("values") {
            None | Some(Value::Null) => None,
            Some(values) => Some(Values::check(values)?),
        };
        let run_as = Accounts::requested(doc)?;
        Ok(Self {
            item_id,
            target,
            assistant_slug,
            values,
            run_as,
        })
    }

    /// Whether the caller may ask for this: a service changes the whole box.
    ///
    /// # Errors
    /// The request is for a service and the caller is not an administrator.
    pub fn allow(&self, admin: bool) -> Result<(), Forbidden> {
        if self.item_id.starts_with("service:") {
            AdminAct::InstallService.allow(admin)
        } else {
            Ok(())
        }
    }

    /// Whether `item` can go where this request puts it.
    ///
    /// # Errors
    /// A service was asked for in one assistant.
    pub fn fits(&self, item: &StoreItem) -> Result<(), Invalid> {
        if self.target == InstallTarget::Assistant && item.kind() == StoreKind::Service {
            return Err(Invalid::new(
                "a service is installed on the box, not in one assistant".into(),
            ));
        }
        Ok(())
    }
}
