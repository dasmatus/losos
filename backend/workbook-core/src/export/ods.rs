//! The members of an `.ods` (`OpenDocument`) spreadsheet, written by hand.

use super::escape::XmlEscape;
use super::member::Member;
use super::table::{Table, Val};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write as _;

/// The writer of an `.ods` file's members.
pub struct Ods;

impl Ods {
    /// The media type, which the first member holds uncompressed.
    #[must_use]
    pub fn mimetype() -> &'static str {
        "application/vnd.oasis.opendocument.spreadsheet"
    }

    /// Every member, in the order the ZIP holds them.
    #[must_use]
    pub fn members(tables: &[Table]) -> Vec<Member> {
        Vec::from([
            Member::stored("mimetype", Self::mimetype().to_string()),
            Member::packed("META-INF/manifest.xml", Self::manifest()),
            Member::packed("content.xml", Self::content(tables)),
            Member::packed("styles.xml", Self::styles()),
            Member::packed("meta.xml", Self::meta()),
        ])
    }

    fn manifest() -> String {
        let mimetype = Self::mimetype();
        let mut s = String::new();
        s.push_str(XmlEscape::declaration());
        s.push_str("<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\">\n");
        let _ = writeln!(
            s,
            "<manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{mimetype}\"/>"
        );
        s.push_str("<manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\n");
        s.push_str("<manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/>\n");
        s.push_str(
            "<manifest:file-entry manifest:full-path=\"meta.xml\" manifest:media-type=\"text/xml\"/>\n",
        );
        s.push_str("</manifest:manifest>");
        s
    }

    fn content(tables: &[Table]) -> String {
        let mut s = String::new();
        s.push_str(XmlEscape::declaration());
        s.push_str("<office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.3\">\n");
        s.push_str("<office:body>\n<office:spreadsheet>\n");
        for t in tables {
            let _ = writeln!(
                s,
                "<table:table table:name=\"{}\">",
                XmlEscape::text(&t.name)
            );
            for row in &t.rows {
                s.push_str("<table:table-row>");
                for cell in row {
                    s.push_str(&Self::cell(cell));
                }
                s.push_str("</table:table-row>\n");
            }
            s.push_str("</table:table>\n");
        }
        s.push_str("</office:spreadsheet>\n</office:body>\n</office:document-content>");
        s
    }

    fn cell(cell: &Val) -> String {
        match cell {
            Val::Empty => "<table:table-cell/>".to_string(),
            Val::Text(t) => {
                let mut s = String::from("<table:table-cell office:value-type=\"string\">");
                for part in t.split('\n') {
                    s.push_str("<text:p>");
                    s.push_str(&XmlEscape::text(part));
                    s.push_str("</text:p>");
                }
                s.push_str("</table:table-cell>");
                s
            }
            Val::Num(n) => {
                let num = XmlEscape::text(&XmlEscape::number(*n));
                format!(
                    "<table:table-cell office:value-type=\"float\" office:value=\"{num}\"><text:p>{num}</text:p></table:table-cell>"
                )
            }
            Val::Bool(b) => {
                let (v, t) = if *b {
                    ("true", "TRUE")
                } else {
                    ("false", "FALSE")
                };
                format!(
                    "<table:table-cell office:value-type=\"boolean\" office:boolean-value=\"{v}\"><text:p>{t}</text:p></table:table-cell>"
                )
            }
        }
    }

    fn styles() -> String {
        let declaration = XmlEscape::declaration();
        format!(
            "{declaration}<office:document-styles xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" office:version=\"1.3\"><office:styles/></office:document-styles>"
        )
    }

    fn meta() -> String {
        let declaration = XmlEscape::declaration();
        format!(
            "{declaration}<office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" office:version=\"1.3\"><office:meta/></office:document-meta>"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Ods, Table, Val};
    use alloc::vec;

    #[test]
    fn every_kind_of_cell_is_written() {
        let rows = vec![vec![
            Val::Text("a\n<b>".into()),
            Val::Num(2.5),
            Val::Bool(true),
            Val::Empty,
        ]];
        let members = Ods::members(&[Table {
            name: "R&D".into(),
            rows,
        }]);
        assert_eq!(members[0].name, "mimetype");
        assert!(members[0].stored && !members[1].stored);
        let content = &members[2].contents;
        for part in [
            "table:name=\"R&amp;D\"",
            "<text:p>a</text:p><text:p>&lt;b&gt;</text:p>",
            "office:value=\"2.5\"",
            "office:boolean-value=\"true\"",
            "<table:table-cell/></table:table-row>",
        ] {
            assert!(content.contains(part), "{part}");
        }
    }
}
