//! `.xlsx`: a ZIP of XML, its shared strings, sheet names and links.

use super::budget::Budget;
use super::notes::Notes;
use super::sheet_xml::SheetXml;
use super::{attrs, local, resolve_ref, text_of, zip_path, Imported, MAX_EXCEL, MAX_SHEETS};
use crate::sheets::store::clean_name;
use quick_xml::{events::Event, reader::Reader};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;

/// The reader of an `.xlsx` workbook.
pub(super) struct Xlsx;

impl Xlsx {
    pub(super) fn parse(
        bytes: &[u8],
        budget: &mut Budget,
    ) -> Result<(Vec<Imported>, Notes), String> {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
        if zip.len() > 2048 {
            return Err("too many entries in the spreadsheet".to_string());
        }
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|e| e.to_string())?;
            if entry.size() > MAX_EXCEL {
                return Err("a spreadsheet entry is too large".to_string());
            }
        }
        // Shared strings: the concatenation of every <t> in an <si>.
        let shared = match zip.by_name("xl/sharedStrings.xml") {
            Ok(entry) => Self::shared_strings(&budget.unpack(entry)?, budget.cells)?,
            Err(_) => Vec::new(),
        };
        let workbook = zip
            .by_name("xl/workbook.xml")
            .map_err(|_| "no xl/workbook.xml".to_string())?;
        let workbook = budget.unpack(workbook)?;
        let names = Self::sheet_names(&workbook)?;
        let rels = zip
            .by_name("xl/_rels/workbook.xml.rels")
            .map_err(|_| "no workbook relationships".to_string())?;
        let rels = budget.unpack(rels)?;
        let links = Self::links(&rels)?;
        let mut out = Vec::new();
        let mut notes = Notes::default();
        let mut seen = BTreeSet::new();
        for (name, rid) in &names {
            let path = links
                .get(rid)
                .ok_or_else(|| format!("no relationship for sheet {name}"))?;
            if !seen.insert(path) {
                return Err(format!("sheet {name} repeats another sheet's cells"));
            }
            let xml = budget.unpack(zip.by_name(path).map_err(|e| e.to_string())?)?;
            out.push(SheetXml::parse(name, &xml, &shared, budget, &mut notes)?);
        }
        Ok((out, notes))
    }

    /// Every `<si>`, each the text of its `<t>`s; no more than cells may be.
    fn shared_strings(xml: &[u8], most: usize) -> Result<Vec<String>, String> {
        let mut shared = Vec::new();
        let mut r = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        let mut in_si = false;
        let mut in_t = false;
        let mut one = String::new();
        loop {
            match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
                Event::Start(e) => {
                    let name = local(e.name().as_ref());
                    if name == "si" {
                        in_si = true;
                        one.clear();
                    }
                    if name == "t" && in_si {
                        in_t = true;
                    }
                }
                Event::Text(e) if in_t => one.push_str(&text_of(&e)),
                Event::GeneralRef(r) if in_t => {
                    if let Some(value) = resolve_ref(r.as_ref()) {
                        one.push_str(&value);
                    }
                }
                Event::End(e) => {
                    let name = local(e.name().as_ref());
                    if name == "t" {
                        in_t = false;
                    }
                    if name == "si" {
                        in_si = false;
                        if shared.len() >= most {
                            return Err("the workbook has too many shared strings".to_string());
                        }
                        shared.push(std::mem::take(&mut one));
                    }
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(shared)
    }

    /// Names and relationship ids from workbook.xml, for as many sheets as
    /// are read.
    fn sheet_names(xml: &[u8]) -> Result<Vec<(String, String)>, String> {
        let mut names: Vec<(String, String)> = Vec::new();
        let mut r = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        loop {
            match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
                Event::Start(e) | Event::Empty(e) if local(e.name().as_ref()) == "sheet" => {
                    let a = attrs(&e);
                    let name = clean_name(a.get("name").map_or("", String::as_str), "Sheet");
                    let rid = a
                        .iter()
                        .find(|(k, _)| k.as_str() == "id" || k.ends_with(":id"))
                        .map_or_default(|(_, v)| v.clone());
                    names.push((name, rid));
                    if names.len() == MAX_SHEETS {
                        break;
                    }
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(names)
    }

    /// Where each relationship id points inside the ZIP.
    fn links(xml: &[u8]) -> Result<BTreeMap<String, String>, String> {
        let mut links: BTreeMap<String, String> = BTreeMap::new();
        let mut r = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        loop {
            match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
                Event::Empty(e) | Event::Start(e) if local(e.name().as_ref()) == "Relationship" => {
                    let a = attrs(&e);
                    if let (Some(id), Some(target)) = (a.get("Id"), a.get("Target")) {
                        links.insert(id.clone(), zip_path(target)?);
                    }
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(links)
    }
}
