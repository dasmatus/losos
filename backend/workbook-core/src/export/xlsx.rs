//! The members of an `.xlsx` (OOXML) workbook, written by hand.

use super::escape::XmlEscape;
use super::member::Member;
use super::table::{Table, Val};
use crate::excel::column::Column;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

/// The writer of an `.xlsx` file's members.
pub struct Xlsx;

impl Xlsx {
    /// Every member, in the order the ZIP holds them.
    #[must_use]
    pub fn members(tables: &[Table]) -> Vec<Member> {
        let count = tables.len();
        let mut members = Vec::from([
            Member::packed("[Content_Types].xml", Self::content_types(count)),
            Member::packed("_rels/.rels", Self::root_links()),
            Member::packed("xl/workbook.xml", Self::workbook(tables)),
            Member::packed("xl/_rels/workbook.xml.rels", Self::links(count)),
            Member::packed("xl/styles.xml", Self::styles()),
        ]);
        for (index, table) in tables.iter().enumerate() {
            let name = format!("xl/worksheets/sheet{}.xml", index + 1);
            members.push(Member::packed(&name, Self::sheet(table)));
        }
        members
    }

    fn content_types(n: usize) -> String {
        let mut ct = String::new();
        ct.push_str(XmlEscape::declaration());
        ct.push_str(
            "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n",
        );
        ct.push_str("<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n");
        ct.push_str("<Default Extension=\"xml\" ContentType=\"application/xml\"/>\n");
        ct.push_str("<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\n");
        ct.push_str("<Override PartName=\"/_rels/.rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n");
        ct.push_str("<Override PartName=\"/xl/_rels/workbook.xml.rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n");
        ct.push_str("<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\n");
        for i in 1..=n {
            let _ = writeln!(ct, "<Override PartName=\"/xl/worksheets/sheet{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>");
        }
        ct.push_str("</Types>");
        ct
    }

    fn root_links() -> String {
        let declaration = XmlEscape::declaration();
        format!(
            "{declaration}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\n</Relationships>"
        )
    }

    fn workbook(tables: &[Table]) -> String {
        let mut wb = String::new();
        wb.push_str(XmlEscape::declaration());
        wb.push_str("<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\n<sheets>\n");
        for (i, t) in tables.iter().enumerate() {
            let _ = writeln!(
                wb,
                "<sheet name=\"{}\" sheetId=\"{}\" r:id=\"rId{}\"/>",
                XmlEscape::text(&t.name),
                i + 1,
                i + 1
            );
        }
        wb.push_str("</sheets>\n</workbook>");
        wb
    }

    fn links(n: usize) -> String {
        let mut rels = String::new();
        rels.push_str(XmlEscape::declaration());
        rels.push_str(
            "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n",
        );
        for i in 1..=n {
            let _ = writeln!(rels, "<Relationship Id=\"rId{i}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{i}.xml\"/>");
        }
        let _ = writeln!(rels, "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>",
            n + 1);
        rels.push_str("</Relationships>");
        rels
    }

    fn styles() -> String {
        let declaration = XmlEscape::declaration();
        format!(
            "{declaration}<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\n<fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>\n<fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills>\n<borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\n<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\n<cellXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/></cellXfs>\n</styleSheet>"
        )
    }

    fn sheet(table: &Table) -> String {
        let mut s = String::new();
        s.push_str(XmlEscape::declaration());
        s.push_str("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\n<sheetData>\n");
        for (ri, row) in table.rows.iter().enumerate() {
            let r = ri + 1;
            let _ = write!(s, "<row r=\"{r}\">");
            for (ci, cell) in row.iter().enumerate() {
                let reference = format!("{}{}", Column::name(ci), r);
                match cell {
                    Val::Empty => {}
                    Val::Text(t) => {
                        let _ = write!(
                            s,
                            "<c r=\"{}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                            reference,
                            XmlEscape::text(t)
                        );
                    }
                    Val::Num(n) => {
                        let _ = write!(
                            s,
                            "<c r=\"{}\"><v>{}</v></c>",
                            reference,
                            XmlEscape::number(*n)
                        );
                    }
                    Val::Bool(b) => {
                        let _ = write!(
                            s,
                            "<c r=\"{}\" t=\"b\"><v>{}</v></c>",
                            reference,
                            i32::from(*b)
                        );
                    }
                }
            }
            s.push_str("</row>\n");
        }
        s.push_str("</sheetData>\n</worksheet>");
        s
    }
}

#[cfg(test)]
mod tests {
    use super::{Table, Val, Xlsx};
    use alloc::vec;

    #[test]
    fn a_sheet_is_written_with_its_references() {
        let rows = vec![
            vec![Val::Text("Qty".into()), Val::Text("Done".into())],
            vec![Val::Num(3.0), Val::Bool(true)],
        ];
        let name = "Data".into();
        let members = Xlsx::members(&[Table { name, rows }]);
        assert_eq!(members.len(), 6);
        assert!(members[2].contents.contains("name=\"Data\" sheetId=\"1\""));
        assert_eq!(members[5].name, "xl/worksheets/sheet1.xml");
        let sheet = &members[5].contents;
        assert!(sheet.contains("<c r=\"A2\"><v>3</v></c><c r=\"B2\" t=\"b\"><v>1</v></c>"));
    }
}
