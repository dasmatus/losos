//! One worksheet's XML, its events handed to the rules that keep the cells.

use super::budget::Budget;
use super::xlsx::Xlsx;
use losos_workbook_core::excel::imported::Imported;
use losos_workbook_core::excel::notes::Notes;
use losos_workbook_core::excel::sheet_cells::SheetCells;
use losos_workbook_core::excel::xml_text::XmlText;
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use std::io::Cursor;

/// The reader of one worksheet.
pub(super) struct SheetXml;

impl SheetXml {
    pub(super) fn parse(
        name: &str,
        xml: &[u8],
        shared: &[String],
        budget: &mut Budget,
        notes: &mut Notes,
    ) -> Result<Imported, String> {
        let mut reader = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        let mut sheet = SheetCells::new();
        loop {
            match reader
                .read_event_into(&mut buf)
                .map_err(|e| e.to_string())?
            {
                Event::Start(e) => {
                    let tag = XmlText::local(e.name().as_ref());
                    sheet.start(tag, || Xlsx::attributes(&e), name)?;
                }
                Event::Text(e) if sheet.capturing() => sheet.text(&XmlText::unescape(e.as_ref())),
                Event::GeneralRef(r) if sheet.capturing() => {
                    if let Some(value) = XmlText::entity(r.as_ref()) {
                        sheet.text(&value);
                    }
                }
                Event::End(e) => {
                    let tag = XmlText::local(e.name().as_ref());
                    sheet.end(&tag, name, shared, budget)?;
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(sheet.finish(name, notes))
    }
}
