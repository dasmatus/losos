//! What the settings form starts from: the settings the panes own, and the
//! box's other `losos.*` lines.

use crate::problem::Problem;
use serde::Deserialize;
use serde_json::{json, Value};

use super::super::form::Settings;
use super::{App, Msg};
use crate::envelope::Transport;
use crate::graph::Ask;

impl App {
    /// Read the form from the box; the first time also ask whether a rebuild
    /// is running.
    pub(super) fn load_settings(&mut self, first: bool) {
        self.spawn(move |transport| Msg::Settings {
            result: Settings::read(transport),
            first_status: first.then(|| transport.query(Ask::BoxStatus).ok()),
        });
    }
}

impl Settings {
    /// The settings and the option document. Apply writes the whole file, so
    /// without the document the form does not open: a draft that lacks the
    /// other lines would delete them. Only a box that says it keeps no
    /// document (`available: false`), or that refuses it to someone who may
    /// not apply either (403), counts as having none.
    fn read(transport: &dyn Transport) -> Result<(Settings, Value), String> {
        let ask = |ask: Ask| transport.query(ask).map_err(Problem::into_message);
        let settings = Settings::deserialize(ask(Ask::Settings)?).map_err(|e| e.to_string())?;
        let told = transport.ask(&Ask::OptionsList.with(Value::Null));
        let options = match told.map_err(Problem::into_message)? {
            refused if refused.status() == 403 => json!({ "available": false }),
            answer => answer.into_result().map_err(Problem::into_message)?,
        };
        if options["available"] != Value::Bool(false) {
            for list in ["options", "stray"] {
                Vec::<Value>::deserialize(&options[list]).map_err(|e| format!("{list}: {e}"))?;
            }
        }
        Ok((settings, options))
    }
}

#[cfg(test)]
mod tests;
