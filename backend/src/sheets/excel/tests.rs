//! What an import may hold, and what it says when it does not fit.

use super::budget::Budget;
use super::xlsx::Xlsx;
use losos_workbook_core::excel::imported::Imported;
use std::fmt::Write as _;
use std::io::{Cursor, Write as _};
use zip::write::SimpleFileOptions;

/// A small workbook: its shared string, its sheet's cells and where each
/// sheet points.
struct Book<'a> {
    shared: &'a str,
    cells: &'a str,
    targets: &'a [&'a str],
}

impl Book<'_> {
    fn xlsx(&self) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let mut member = |name: &str, body: &str| {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        };
        let (mut sheets, mut links) = (String::new(), String::new());
        for (number, target) in self.targets.iter().enumerate() {
            write!(sheets, "<sheet name=\"S{number}\" r:id=\"r{number}\"/>").unwrap();
            write!(
                links,
                "<Relationship Id=\"r{number}\" Target=\"{target}\"/>"
            )
            .unwrap();
        }
        member(
            "xl/workbook.xml",
            &format!("<workbook><sheets>{sheets}</sheets></workbook>"),
        );
        member(
            "xl/_rels/workbook.xml.rels",
            &format!("<Relationships>{links}</Relationships>"),
        );
        member(
            "xl/sharedStrings.xml",
            &format!("<sst><si><t>{}</t></si></sst>", self.shared),
        );
        let sheet = format!("<worksheet><row r=\"1\">{}</row></worksheet>", self.cells);
        member("xl/worksheets/a.xml", &sheet);
        member("xl/worksheets/b.xml", &sheet);
        zip.finish().unwrap().into_inner()
    }

    fn read(&self, budget: &mut Budget) -> Result<Vec<Imported>, String> {
        Xlsx::parse(&self.xlsx(), budget).map(|(sheets, _)| sheets)
    }

    /// The import's error, which it must have.
    fn refused(&self, mut budget: Budget) -> String {
        self.read(&mut budget)
            .err()
            .expect("the import went through")
    }
}

#[test]
fn a_repeated_shared_string_is_charged_each_time() {
    let book = Book {
        shared: "0123456789",
        cells: r#"<c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>0</v></c>"#,
        targets: &["worksheets/a.xml"],
    };
    let mut budget = Budget {
        text: 20,
        ..Budget::default()
    };
    assert_eq!(book.read(&mut budget).unwrap()[0].headers.len(), 2);
    assert_eq!(budget.text, 0);
    let refused = book.refused(Budget {
        text: 19,
        ..Budget::default()
    });
    assert!(refused.contains("too much text"), "{refused}");
}

#[test]
fn all_sheets_share_one_budget() {
    let book = Book {
        shared: "",
        cells: r#"<c r="A1"><v>1</v></c><c r="B1"><f>A1</f><v>1</v></c>"#,
        targets: &["worksheets/a.xml", "worksheets/b.xml"],
    };
    let mut budget = Budget {
        cells: 4,
        ..Budget::default()
    };
    assert_eq!(book.read(&mut budget).unwrap().len(), 2);
    let unpacked = Budget::default().unpacked - budget.unpacked;
    let refused = book.refused(Budget {
        cells: 3,
        ..Budget::default()
    });
    assert!(refused.contains("too many cells"), "{refused}");
    let refused = book.refused(Budget {
        unpacked: unpacked - 1,
        ..Budget::default()
    });
    assert!(refused.contains("unpacks"), "{refused}");
    let refused = book.refused(Budget {
        text: 3,
        ..Budget::default()
    });
    assert!(refused.contains("too much text"), "{refused}");
}

#[test]
fn two_sheets_cannot_be_one_worksheet() {
    let refused = Book {
        shared: "",
        cells: "",
        targets: &["worksheets/a.xml", "/xl/./worksheets/a.xml"],
    }
    .refused(Budget::default());
    assert!(refused.contains("repeats"), "{refused}");
}
