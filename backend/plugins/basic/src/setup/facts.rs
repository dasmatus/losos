//! What the box says about itself for the first step: its name and the
//! certificate to install (modules/setup.nix's state.json, read the way
//! screens/wizard/api.ts reads it).

use alloc::string::{String, ToString};
use serde_json::Value;

/// The box's own certificate.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Certificate {
    url: String,
    /// The day it runs out, as RFC 3339.
    expires: String,
}

#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Facts {
    name: String,
    fqdn: String,
    certificate: Option<Certificate>,
}

impl Facts {
    /// `state` is state.json.
    pub(crate) fn of(state: &Value) -> Option<Facts> {
        let text = |key: &str| state[key].as_str().map(str::to_string);
        let certificate = (state["tls"] == true)
            .then(|| Certificate::of(&state["certificate"]))
            .flatten();
        Some(Facts {
            name: text("hostName")?,
            fqdn: text("fqdn")?,
            certificate,
        })
    }
}

impl Certificate {
    fn of(value: &Value) -> Option<Certificate> {
        let text = |found: &Value| found.as_str().map(str::to_string);
        Some(Certificate {
            url: text(&value["url"])?,
            expires: text(&value["expires"]).unwrap_or_default(),
        })
    }
}
