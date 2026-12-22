//! The account a Docker Hub service runs as, and whether this box lets it
//! run as that account now. `notshared` is the owner's and always open;
//! `shared` and `kindashared` open with their side. The sync worker in
//! modules/quadlets.nix checks the same again against the built system.

use serde::Serialize;
use serde_json::Value;

use super::{Catalogue, Closed, Invalid, Look, StoreKind, StoreList};
use crate::apps::RunAs;
use crate::losos::Losos;
use crate::model::Settings;

/// Why an account cannot take a service now: 409 with this reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Unavailable {
    /// `shared` needs the box to share its storage in a mesh.
    SharedSideOff,
    /// `kindashared` needs the box to share with its local gateways.
    SharingLocallyOff,
}

impl Unavailable {
    /// The reason as the 409's `reason` names it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SharedSideOff => "sharedSideOff",
            Self::SharingLocallyOff => "sharingLocallyOff",
        }
    }

    /// The sentence the 409's `error` carries.
    #[must_use]
    pub fn sentence(self) -> &'static str {
        match self {
            Self::SharedSideOff => {
                "a service runs as shared only while this box shares its storage in a mesh"
            }
            Self::SharingLocallyOff => {
                "a service runs as kindashared only while this box shares with its local gateways"
            }
        }
    }
}

/// Which of the two sharing accounts are open on this box now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accounts {
    shared: bool,
    kindashared: bool,
}

impl Accounts {
    /// The open accounts the box's settings give: the same rule as
    /// `lososInternal.sharedSide` and `lososInternal.kindasharedSide`.
    #[must_use]
    pub fn of(settings: &Settings) -> Self {
        Self {
            shared: settings.sharing_my_storage.on() && settings.cluster_enable.on(),
            kindashared: settings.sharing_locally.on(),
        }
    }

    /// The open accounts of the box behind `l`.
    ///
    /// # Errors
    /// The box's settings cannot be read.
    pub fn read<L: Losos + ?Sized>(losos: &mut L) -> anyhow::Result<Self> {
        Ok(Self::of(&crate::overrides::parse_settings(
            &losos.read_overrides()?,
        )))
    }

    /// Why `run_as` is closed now, or nothing when it is open.
    #[must_use]
    pub fn refusal(self, run_as: RunAs) -> Option<Unavailable> {
        match run_as {
            RunAs::Notshared => None,
            RunAs::Shared => (!self.shared).then_some(Unavailable::SharedSideOff),
            RunAs::Kindashared => (!self.kindashared).then_some(Unavailable::SharingLocallyOff),
        }
    }

    /// Every account a service may run as now, the owner's first.
    #[must_use]
    pub fn open(self) -> Vec<RunAs> {
        [RunAs::Notshared, RunAs::Shared, RunAs::Kindashared]
            .into_iter()
            .filter(|run_as| self.refusal(*run_as).is_none())
            .collect()
    }

    /// The `runAs` of an install request: absent is nothing, any other
    /// word than the three accounts is refused.
    ///
    /// # Errors
    /// `runAs` is not a string naming one of the three accounts.
    pub fn requested(doc: &Value) -> Result<Option<RunAs>, Invalid> {
        match doc.get("runAs") {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(raw)) => RunAs::parse(raw)
                .map(Some)
                .ok_or_else(|| Invalid("runAs must be notshared, shared or kindashared".into())),
            Some(_) => Err(Invalid("runAs must be a string".into())),
        }
    }

    /// The account an install of `kind` runs as: a service the one asked
    /// for (the owner's by default) if it is open, anything else nothing.
    /// # Errors
    /// An add-on asks for another account than the owner's (400), or the
    /// account a service asks for is closed now (409).
    pub fn decide(self, kind: StoreKind, asked: Option<RunAs>) -> anyhow::Result<Option<RunAs>> {
        if kind != StoreKind::Service {
            return match asked {
                None | Some(RunAs::Notshared) => Ok(None),
                Some(_) => Err(Invalid("only a service runs as another account".into()).into()),
            };
        }
        let run_as = asked.unwrap_or(RunAs::Notshared);
        match self.refusal(run_as) {
            Some(why) => Err(Closed::Account(why).into()),
            None => Ok(Some(run_as)),
        }
    }
}

/// Answer of `GET /api/store/services`: the catalogue and the accounts a
/// service may run as now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServiceList {
    #[serde(flatten)]
    pub list: StoreList,
    #[serde(rename = "runAs")]
    pub run_as: Vec<RunAs>,
}

impl ServiceList {
    /// The Docker Hub catalogue of the box behind `l`, with its open accounts.
    ///
    /// # Errors
    /// The box's settings cannot be read.
    pub fn of<L: Losos + ?Sized>(losos: &mut L, look: Look) -> anyhow::Result<Self> {
        let run_as = Accounts::read(losos)?.open();
        let list = Catalogue::services(losos, look);
        Ok(Self { list, run_as })
    }
}
