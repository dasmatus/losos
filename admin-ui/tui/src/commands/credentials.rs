//! `losos credentials`: the box's own secrets, by name.

use std::fmt::Write as _;

use serde_json::{json, Value};

use super::{pick_host, transport_for, Io};
use crate::cli::CredentialsCommand;
use crate::graph::Ask;
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::HostKind;

impl Io {
    /// The Credentials pane, in a terminal: what each secret is, never its value.
    pub(super) fn credentials(
        &mut self,
        host: Option<&str>,
        command: CredentialsCommand,
    ) -> Result<u8> {
        let record = pick_host(&self.vault(), host, Some(HostKind::Box))?;
        if record.kind() != HostKind::Box {
            return Err(Problem::new(
                "losos::host",
                tr!("tui.credentials.notBox", url = record.url()),
            ));
        }
        let session = transport_for(self, &record)?;
        match command {
            CredentialsCommand::List => {
                let view = session.query(Ask::CredentialsList)?;
                for line in Listing::lines(&view) {
                    self.line(line);
                }
            }
            CredentialsCommand::Rotate { name } => {
                // Anything but a credential's own shape is refused here rather
                // than sent.
                if name.is_empty()
                    || !name
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                {
                    return Err(Problem::new(
                        "losos::credential",
                        tr!("tui.credentials.badName", name = &name),
                    ));
                }
                let made = session.mutate(Ask::CredentialRotate, json!({ "name": name }))?;
                let units = Listing::strings(&made["credential"]["services"]);
                if units.is_empty() {
                    self.line(tr!("tui.credentials.rotated", name = &name));
                } else {
                    self.line(tr!(
                        "tui.credentials.rotatedRestarted",
                        name = &name,
                        units = units.join(", ")
                    ));
                }
            }
        }
        Ok(0)
    }
}

/// The store as lines: what the credentials are sealed to, one row for
/// each, and the ones that can be made new.
struct Listing;

impl Listing {
    fn lines(view: &Value) -> Vec<String> {
        let mut out = vec![tr!(match view["key"].as_str() {
            Some("tpm2") => "tui.credentials.sealedTpm",
            _ => "tui.credentials.sealedHost",
        })];
        let list = view["credentials"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        if list.is_empty() {
            out.push(tr!("tui.credentials.none"));
            return out;
        }
        let name = |row: &Value| row["name"].as_str().unwrap_or_default().to_string();
        let width = list.iter().map(|row| name(row).len()).max().unwrap_or(0);
        out.extend(
            list.iter()
                .map(|row| format!("{:<width$}  {}", name(row), Self::state(row))),
        );
        let rotatable: Vec<String> = list
            .iter()
            .filter(|row| row["rotate"] == true)
            .map(name)
            .collect();
        if !rotatable.is_empty() {
            out.push(String::new());
            out.push(tr!(
                "tui.credentials.canRotate",
                names = rotatable.join(", ")
            ));
        }
        out
    }

    /// Who gave the value and when, what reads it, and what the boot did.
    fn state(row: &Value) -> String {
        let state = tr!(match (row["set"] == true, row["source"].as_str()) {
            (false, _) => "tui.credentials.notSet",
            (true, Some("owner")) => "tui.credentials.byOwner",
            (true, _) => "tui.credentials.byBox",
        });
        let when = row["updated"]
            .as_i64()
            .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0))
            .map_or_else(|| "-".into(), |at| at.format("%Y-%m-%d").to_string());
        let mut out = format!("{state}  {when}");
        let services = Self::strings(&row["services"]);
        if !services.is_empty() {
            let read_by = tr!("tui.credentials.readBy", units = services.join(", "));
            let _ = write!(out, "  {read_by}");
        }
        if row["adopted"] == true {
            let _ = write!(out, "  ({})", tr!("tui.credentials.adopted"));
        }
        if row["remade"] == true {
            let _ = write!(out, "  ({})", tr!("tui.credentials.remade"));
        }
        out
    }

    fn strings(list: &Value) -> Vec<String> {
        let texts = list.as_array().into_iter().flatten();
        texts
            .filter_map(|text| text.as_str().map(str::to_string))
            .collect()
    }
}
