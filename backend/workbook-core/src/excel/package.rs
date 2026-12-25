//! The parts of an `.xlsx` beside its sheets: where each sheet is inside the
//! ZIP and the strings the sheets share.

use super::limits::ExcelLimit;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The attributes of an XML element, by name.
type Attributes = BTreeMap<String, String>;

/// The members of the ZIP, as the workbook names them.
pub struct Package;

impl Package {
    /// Refuses a ZIP of too many members before any of them is opened.
    /// # Errors
    /// When it has more than a workbook needs.
    pub fn entries(count: usize) -> Result<(), String> {
        if count > 2048 {
            return Err("too many entries in the spreadsheet".to_string());
        }
        Ok(())
    }

    /// Refuses a member whose header claims too much.
    /// # Errors
    /// When it is larger than a whole spreadsheet may be.
    pub fn entry(size: u64) -> Result<(), String> {
        if size > ExcelLimit::File as u64 {
            return Err("a spreadsheet entry is too large".to_string());
        }
        Ok(())
    }

    /// The relationship id a `<sheet>` element carries, empty without one.
    #[must_use]
    pub fn sheet_link(attributes: &Attributes) -> String {
        attributes
            .iter()
            .find(|(name, _)| name.as_str() == "id" || name.ends_with(":id"))
            .map(|(_, link)| link.clone())
            .unwrap_or_default()
    }

    /// Resolves a relationship target to a member under `xl/`, refusing any
    /// attempt to walk out of the archive.
    /// # Errors
    /// When the target leaves `xl/` or holds a byte no member name has.
    pub fn member(target: &str) -> Result<String, String> {
        let mut parts = Vec::new();
        for part in target.trim_start_matches('/').split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts
                        .pop()
                        .ok_or_else(|| "zip path escapes xl/".to_string())?;
                }
                other if other.contains('\\') || other.contains('\0') => {
                    return Err("unsafe zip path".to_string());
                }
                other => parts.push(other),
            }
        }
        // A relationship target in workbook.xml is relative to xl/, so a
        // plain "worksheets/sheet1.xml" means "xl/worksheets/sheet1.xml".
        if parts.first().copied() != Some("xl") {
            parts.insert(0, "xl");
        }
        Ok(parts.join("/"))
    }
}

/// Where each relationship id points inside the ZIP, and which members were
/// already read.
#[derive(Default)]
pub struct Links {
    members: BTreeMap<String, String>,
    read: Vec<String>,
}

impl Links {
    /// Keeps one `<Relationship>`, if it has an id and a target.
    /// # Errors
    /// When the target leaves `xl/`.
    pub fn add(&mut self, attributes: &Attributes) -> Result<(), String> {
        if let (Some(id), Some(target)) = (attributes.get("Id"), attributes.get("Target")) {
            self.members.insert(id.clone(), Package::member(target)?);
        }
        Ok(())
    }

    /// The member that holds the sheet, each member handed out once.
    /// # Errors
    /// When the sheet points nowhere, or at another sheet's cells.
    pub fn sheet(&mut self, name: &str, link: &str) -> Result<&str, String> {
        let member = self
            .members
            .get(link)
            .ok_or_else(|| format!("no relationship for sheet {name}"))?;
        if self.read.contains(member) {
            return Err(format!("sheet {name} repeats another sheet's cells"));
        }
        self.read.push(member.clone());
        Ok(member)
    }
}

/// The shared strings read so far: every `<si>`, each the text of its `<t>`s.
#[derive(Default)]
pub struct SharedStrings {
    in_item: bool,
    in_text: bool,
    one: String,
    all: Vec<String>,
}

impl SharedStrings {
    /// An element's start, by its local name.
    pub fn start(&mut self, tag: &str) {
        if tag == "si" {
            self.in_item = true;
            self.one.clear();
        }
        if tag == "t" && self.in_item {
            self.in_text = true;
        }
    }

    /// Whether text here belongs to a string.
    #[must_use]
    pub fn capturing(&self) -> bool {
        self.in_text
    }

    /// Text or a resolved entity inside a string.
    pub fn text(&mut self, value: &str) {
        self.one.push_str(value);
    }

    /// An element's end; no more strings are kept than there may be cells.
    /// # Errors
    /// When there are more than `most` strings.
    pub fn end(&mut self, tag: &str, most: usize) -> Result<(), String> {
        if tag == "t" {
            self.in_text = false;
        }
        if tag == "si" {
            self.in_item = false;
            if self.all.len() >= most {
                return Err("the workbook has too many shared strings".to_string());
            }
            self.all.push(core::mem::take(&mut self.one));
        }
        Ok(())
    }

    /// The strings, in the order cells number them.
    #[must_use]
    pub fn into_list(self) -> Vec<String> {
        self.all
    }
}

#[cfg(test)]
mod tests;
