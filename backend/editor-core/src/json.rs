//! The answers as the admin pages' editor reads them. Every language's
//! WebAssembly writes them this one way.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use serde_json::{json, Value};

use crate::{Call, Flaw, Hover, Offers};

impl Offers {
    /// `{"from", "offers": [{"name", "sort", "shape", "snippet", "about"}]}`.
    #[must_use]
    pub fn json(&self) -> String {
        let offers = self.offers().iter().map(|offer| {
            json!({
                "name": offer.name(),
                "sort": offer.sort().name(),
                "shape": offer.shape(),
                "snippet": offer.snippet(),
                "about": offer.about(),
            })
        });
        json!({ "from": self.range().start, "offers": offers.collect::<Value>() }).to_string()
    }
}

impl Hover {
    /// `{"from", "to", "shape", "about"}`.
    #[must_use]
    pub fn json(&self) -> String {
        json!({
            "from": self.range().start,
            "to": self.range().end,
            "shape": self.shape(),
            "about": self.about(),
        })
        .to_string()
    }
}

impl Call {
    /// `{"at", "name", "takes": […], "gives", "argument", "about"}`.
    #[must_use]
    pub fn json(&self) -> String {
        json!({
            "at": self.at(),
            "name": self.name(),
            "takes": self.takes(),
            "gives": self.gives(),
            "argument": self.argument(),
            "about": self.about(),
        })
        .to_string()
    }
}

impl Flaw {
    /// `[{"from", "to", "severity", "says", "translated", "holes"}]`.
    #[must_use]
    pub fn json(flaws: &[Flaw]) -> String {
        let written: Vec<Value> = flaws
            .iter()
            .map(|flaw| {
                let holes = flaw.holes().iter();
                let holes = holes.map(|(name, value)| ((*name).to_string(), json!(value)));
                json!({
                    "from": flaw.range().start,
                    "to": flaw.range().end,
                    "severity": flaw.severity().name(),
                    "says": flaw.says(),
                    "translated": flaw.translated(),
                    "holes": Value::Object(holes.collect()),
                })
            })
            .collect();
        Value::Array(written).to_string()
    }
}
