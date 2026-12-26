//! The components of a mini-app, and the box's colours.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde_json::{Map, Value};

use super::{Api, Member};
use crate::kind::Kind;

impl Api {
    /// With one more name every script has: a value of this kind.
    pub(crate) fn with(mut self, name: &str, kind: &Kind) -> Api {
        let globals = self.ours.get_mut("globals").and_then(Value::as_object_mut);
        if let Some(globals) = globals {
            // Before the ones that are always there.
            globals.shift_insert(0, name.to_string(), Value::String(kind.says()));
        }
        self
    }

    fn written_components(&self) -> impl Iterator<Item = (&String, &Map<String, Value>)> {
        let components = self.ours.get("components").and_then(Value::as_object);
        let components = components.into_iter().flatten();
        components.filter_map(|(name, props)| Some((name, props.as_object()?)))
    }

    /// The components an app may use; a widget has none.
    pub(crate) fn components(&self) -> Vec<String> {
        self.written_components()
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// The props of a component, if it is one of ours.
    pub(crate) fn props(&self, component: &str) -> Option<Vec<Member>> {
        let mut components = self.written_components();
        let (_, props) = components.find(|(name, _)| *name == component)?;
        let abouts = self.ours.get("abouts");
        let read = props.iter().map(|(name, says)| {
            let own = abouts.and_then(|abouts| abouts.get(format!("{component}.{name}")));
            let about = own.and_then(Value::as_str).unwrap_or(name);
            let about = format!("codeHelp.prop.{about}");
            Member::read(name, says.as_str().unwrap_or("any"), Some(about))
        });
        Some(read.collect())
    }

    /// The colours and fonts the box gives as variables of a stylesheet.
    pub(crate) fn colours() -> Vec<String> {
        serde_json::from_str(include_str!("../../api/colours.json")).unwrap_or_default()
    }

    /// The key of a colour's description, if it is one of the box's.
    pub(crate) fn colour_about(name: &str) -> Option<String> {
        let known = Self::colours().iter().any(|colour| colour == name);
        known.then(|| format!("codeHelp.colour.{}", name.trim_start_matches('-')))
    }

    /// Every key a description is kept under, for the check that none is
    /// missing.
    pub(crate) fn keys(&self) -> Vec<String> {
        let kinds = self.ours.iter().filter(|(name, _)| {
            !name.contains(':') && !matches!(name.as_str(), "globals" | "components" | "abouts")
        });
        let members = kinds.flat_map(|(kind, members)| {
            let members = members.as_object().into_iter().flatten();
            members.map(move |(member, _)| format!("codeHelp.{kind}.{member}"))
        });
        let mut keys: Vec<String> = members.collect();
        keys.extend(self.globals().iter().filter_map(|one| one.about().clone()));
        for component in self.components() {
            let props = self.props(&component).unwrap_or_default();
            keys.extend(props.iter().filter_map(|prop| prop.about().clone()));
            keys.push(format!("codeHelp.{component}"));
        }
        let readings = self.choices(&crate::kind::Kind::Named("Reading".to_string()));
        let readings = readings.unwrap_or_default().into_iter();
        keys.extend(readings.map(|reading| format!("codeHelp.reading.{reading}")));
        keys.extend(
            Self::colours()
                .iter()
                .filter_map(|colour| Self::colour_about(colour)),
        );
        keys
    }
}
