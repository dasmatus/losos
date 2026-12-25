//! `.xlsx`: a ZIP of XML, its shared strings, sheet names and links.

use super::budget::{Budget, Unpack};
use super::sheet_xml::SheetXml;
use crate::sheets::store::clean_name;
use losos_workbook_core::excel::package::{Links, Package, SharedStrings};
use losos_workbook_core::excel::xml_text::XmlText;
use losos_workbook_core::excel::{imported::Imported, limits::ExcelLimit, notes::Notes};
use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;
use std::collections::BTreeMap;
use std::io::Cursor;

/// The reader of an `.xlsx` workbook.
pub(super) struct Xlsx;

impl Xlsx {
    pub(super) fn parse(
        bytes: &[u8],
        budget: &mut Budget,
    ) -> Result<(Vec<Imported>, Notes), String> {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
        Package::entries(zip.len())?;
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|e| e.to_string())?;
            Package::entry(entry.size())?;
        }
        // Shared strings: the concatenation of every <t> in an <si>.
        let shared = match zip.by_name("xl/sharedStrings.xml") {
            Ok(entry) => Self::shared_strings(&budget.unpack(entry)?, budget.cells())?,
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
        let mut links = Self::links(&rels)?;
        let mut out = Vec::new();
        let mut notes = Notes::default();
        for (name, rid) in &names {
            let path = links.sheet(name, rid)?;
            let xml = budget.unpack(zip.by_name(path).map_err(|e| e.to_string())?)?;
            out.push(SheetXml::parse(name, &xml, &shared, budget, &mut notes)?);
        }
        Ok((out, notes))
    }

    /// Every `<si>`, each the text of its `<t>`s; no more than cells may be.
    fn shared_strings(xml: &[u8], most: usize) -> Result<Vec<String>, String> {
        let mut shared = SharedStrings::default();
        let mut r = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        loop {
            match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
                Event::Start(e) => shared.start(&XmlText::local(e.name().as_ref())),
                Event::Text(e) if shared.capturing() => {
                    shared.text(&XmlText::unescape(e.as_ref()));
                }
                Event::GeneralRef(r) if shared.capturing() => {
                    if let Some(value) = XmlText::entity(r.as_ref()) {
                        shared.text(&value);
                    }
                }
                Event::End(e) => shared.end(&XmlText::local(e.name().as_ref()), most)?,
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(shared.into_list())
    }

    /// An element's attributes, one that cannot be read left out.
    pub(super) fn attributes(element: &BytesStart<'_>) -> BTreeMap<String, String> {
        element
            .attributes()
            .filter_map(Result::ok)
            .map(|a| (a.key.as_ref().to_string(), a.value.as_ref().to_string()))
            .collect()
    }

    /// Names and relationship ids from workbook.xml, for as many sheets as
    /// are read.
    fn sheet_names(xml: &[u8]) -> Result<Vec<(String, String)>, String> {
        let mut names: Vec<(String, String)> = Vec::new();
        let mut r = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        loop {
            match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
                Event::Start(e) | Event::Empty(e)
                    if XmlText::local(e.name().as_ref()) == "sheet" =>
                {
                    let a = Self::attributes(&e);
                    let name = clean_name(a.get("name").map_or("", String::as_str), "Sheet");
                    names.push((name, Package::sheet_link(&a)));
                    if names.len() == ExcelLimit::Sheets.count() {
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
    fn links(xml: &[u8]) -> Result<Links, String> {
        let mut links = Links::default();
        let mut r = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        loop {
            match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
                Event::Empty(e) | Event::Start(e)
                    if XmlText::local(e.name().as_ref()) == "Relationship" =>
                {
                    links.add(&Self::attributes(&e))?;
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(links)
    }
}
