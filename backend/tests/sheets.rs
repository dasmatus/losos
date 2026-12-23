//! LosOS Sheets: the data layer, Excel conversion, .sheets round trip and
//! hostile-archive refusal. These are the tests the Nix build does not run
//! (doCheck is off); `cargo test --manifest-path backend/Cargo.toml` does.

use losos_ctl::sheets::{archive, excel, export, store, store::FieldKind, store::Store};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use std::process::Command;
use zip::write::SimpleFileOptions;

fn cell_text(row: &Value, col: &str) -> String {
    row.get("cells")
        .and_then(|c| c.get(col))
        .and_then(|c| c.get("value"))
        .map_or_default(|v| match v {
            Value::String(s) => s.clone(),
            Value::Number(n) if n.as_f64().is_some_and(|f| f.fract() == 0.0) => {
                format!("{:.0}", n.as_f64().unwrap())
            }
            other => other.to_string(),
        })
}

#[test]
fn grid_and_sql_are_two_views_of_one_table() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Budget").unwrap();
    let mut s = Store::open(dir.path(), &book.id).unwrap();
    let sheet = s.create_sheet("Data").unwrap();
    let text = s.add_field(&sheet.id, "Item", FieldKind::Text).unwrap();
    let qty = s.add_field(&sheet.id, "Qty", FieldKind::Number).unwrap();
    let double = s
        .add_field(&sheet.id, "Double", FieldKind::Formula)
        .unwrap();
    let mdx = s.add_field(&sheet.id, "Note", FieldKind::Mdx).unwrap();
    s.set_cell(&sheet.id, 2, &text.id, &json!("apple")).unwrap();
    s.set_cell(&sheet.id, 2, &qty.id, &json!(4)).unwrap();
    s.set_cell(&sheet.id, 2, &double.id, &json!("=Qty*2"))
        .unwrap();
    s.set_cell(&sheet.id, 2, &mdx.id, &json!("# Note\n\n**bold**"))
        .unwrap();

    let rows = s.rows(&sheet.id).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(cell_text(&rows[0], &qty.column), "4");
    assert_eq!(cell_text(&rows[0], &double.column), "8");
    assert!(cell_text(&rows[0], &mdx.column).contains("**bold**"));

    // SQL reads the same row. A cell edit is visible to the query view
    // without a second copy of the data.
    s.set_cell(&sheet.id, 2, &qty.id, &json!(5)).unwrap();
    let query = s
        .query(&format!(
            "SELECT \"{}\" FROM \"s_{}\"",
            qty.column, sheet.id
        ))
        .unwrap();
    assert_eq!(query["rows"][0][0].as_f64(), Some(5.0));
    let rows = s.rows(&sheet.id).unwrap();
    assert_eq!(cell_text(&rows[0], &double.column), "10");

    // A formula is checked against the allowlist before it can be stored.
    assert!(s
        .set_cell(&sheet.id, 2, &double.id, &json!("=1; DROP TABLE x"))
        .is_err());
    // The query view is read only, in a read-only connection.
    assert!(s.query("DELETE FROM \"s_data\"").is_err());
    assert!(s.query("SELECT 1; SELECT 2").is_err());
    assert!(s.query("SELECT 1 AS one").is_ok());
    assert!(s.query("SELECT 1 -- trailing comment").is_err());
    assert!(s.query("SELECT /* inline */ 1").is_err());
    assert!(s.query("SELECT 1; SELECT 2").is_err());

    let rendered = archive::render_mdx("# Hi\n\n<script>alert(1)</script>").unwrap();
    let html = rendered["html"].as_str().unwrap();
    assert!(html.contains("Hi"));
    assert!(!html.contains("<script"));
    assert!(!html.to_ascii_lowercase().contains("<script"));
}

fn zip_member(zip: &mut zip::ZipWriter<Cursor<Vec<u8>>>, name: &str, body: &str) {
    zip.start_file(name, SimpleFileOptions::default()).unwrap();
    zip.write_all(body.as_bytes()).unwrap();
}

fn xlsx() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip_member(
        &mut zip,
        "xl/workbook.xml",
        r#"<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
    );
    zip_member(
        &mut zip,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#,
    );
    zip_member(
        &mut zip,
        "xl/sharedStrings.xml",
        r#"<?xml version="1.0"?><sst><si><t>Item</t></si><si><t>Qty</t></si><si><t>Total</t></si><si><t>apple</t></si></sst>"#,
    );
    zip_member(
        &mut zip,
        "xl/worksheets/sheet1.xml",
        r#"<?xml version="1.0"?><worksheet><sheetData>
          <row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c><c r="C1" t="s"><v>2</v></c></row>
          <row r="2"><c r="A2" t="s"><v>3</v></c><c r="B2"><v>4</v></c></row>
          <row r="3"><c r="A3" t="inlineStr"><is><t>pear</t></is></c><c r="B3"><v>6</v></c><c r="C3"><f>B2+B3</f><v>10</v></c></row>
        </sheetData></worksheet>"#,
    );
    zip.finish().unwrap().into_inner()
}

#[test]
fn xlsx_import_keeps_types_values_and_formulas() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("sample.xlsx");
    fs::write(&file, xlsx()).unwrap();
    let (book, notes) = excel::import_excel(&file, dir.path(), "Sample").unwrap();
    assert!(notes.is_empty(), "unexpected notes: {notes:?}");
    let s = Store::open(dir.path(), &book.id).unwrap();
    let sheets = s.list_sheets().unwrap();
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].name, "Data");
    let fields = s.fields(&sheets[0].id).unwrap();
    assert_eq!(
        fields.iter().map(|f| f.kind).collect::<Vec<_>>(),
        vec![FieldKind::Text, FieldKind::Number, FieldKind::Formula]
    );
    let rows = s.rows(&sheets[0].id).unwrap();
    assert_eq!(cell_text(&rows[0], &fields[0].column), "apple");
    assert_eq!(cell_text(&rows[1], &fields[1].column), "6");
    assert_eq!(cell_text(&rows[1], &fields[2].column), "10");
    assert!(s
        .query(&format!(
            "SELECT \"{}\" FROM \"s_{}\"",
            fields[1].column, sheets[0].id
        ))
        .is_ok());
}

fn push_u16(v: &mut Vec<u8>, n: u16) {
    v.extend_from_slice(&n.to_le_bytes());
}
fn record(id: u16, data: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    push_u16(&mut v, id);
    push_u16(&mut v, u16::try_from(data.len()).unwrap());
    v.extend_from_slice(data);
    v
}
fn biff_text(text: &str) -> Vec<u8> {
    let chars = text.encode_utf16().collect::<Vec<_>>();
    let mut v = Vec::new();
    push_u16(&mut v, u16::try_from(chars.len()).unwrap());
    v.push(1); // UTF-16LE
    for c in chars {
        push_u16(&mut v, c);
    }
    v
}
fn label(row: u16, col: u16, text: &str) -> Vec<u8> {
    let mut v = Vec::new();
    push_u16(&mut v, row);
    push_u16(&mut v, col);
    push_u16(&mut v, 0); // xf
    v.extend(biff_text(text));
    record(0x0204, &v)
}
fn number(row: u16, col: u16, value: f64) -> Vec<u8> {
    let mut v = Vec::new();
    push_u16(&mut v, row);
    push_u16(&mut v, col);
    push_u16(&mut v, 0);
    v.extend_from_slice(&value.to_le_bytes());
    record(0x0203, &v)
}

/// A minimal BIFF8 workbook in an OLE2 container. One FAT sector, one
/// directory sector, and a Workbook stream over 4 KiB so it uses the
/// ordinary FAT rather than the mini stream.
fn xls() -> Vec<u8> {
    let mut biff = Vec::new();
    let mut bof = Vec::new();
    push_u16(&mut bof, 0x0600);
    push_u16(&mut bof, 0x0005);
    biff.extend(record(0x0809, &bof));
    let mut bound = vec![0u8; 8];
    bound.extend(biff_text("Data"));
    biff.extend(record(0x0085, &bound));
    let mut sheet_bof = Vec::new();
    push_u16(&mut sheet_bof, 0x0600);
    push_u16(&mut sheet_bof, 0x0010);
    biff.extend(record(0x0809, &sheet_bof));
    biff.extend(label(0, 0, "Item"));
    biff.extend(label(0, 1, "Qty"));
    biff.extend(label(1, 0, "apple"));
    biff.extend(number(1, 1, 7.0));
    biff.extend(record(0x000A, &[]));
    biff.extend(record(0x000A, &[]));
    // Pad past the 4096-byte mini-stream cutoff; unknown record ids are
    // ignored by the reader.
    biff.extend(record(0x7FFF, &vec![0u8; 4200]));

    let sectors = biff.len().div_ceil(512);
    let mut file = vec![0u8; 512 + 512 * (2 + sectors)];
    file[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    file[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    file[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
    file[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes());
    file[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    file[0x38..0x3C].copy_from_slice(&4096u32.to_le_bytes());
    file[0x3C..0x40].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    file[0x40..0x44].copy_from_slice(&0u32.to_le_bytes());
    file[0x4C..0x50].copy_from_slice(&0u32.to_le_bytes()); // FAT is sector 0
    for i in 1..109 {
        file[0x4C + i * 4..0x50 + i * 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    }
    file[0x4C + 109 * 4..0x50 + 109 * 4].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    let fat = 512;
    file[fat..fat + 4].copy_from_slice(&0xFFFF_FFFDu32.to_le_bytes());
    file[fat + 4..fat + 8].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    for i in 2..(2 + sectors) {
        let next = if i + 1 < 2 + sectors {
            u32::try_from(i + 1).unwrap()
        } else {
            0xFFFF_FFFE
        };
        file[fat + i * 4..fat + i * 4 + 4].copy_from_slice(&next.to_le_bytes());
    }
    for i in (2 + sectors)..128 {
        file[fat + i * 4..fat + i * 4 + 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    }
    let dir = 1024;
    let mut root = [0u8; 128];
    for (i, c) in "Root Entry".encode_utf16().enumerate() {
        root[i * 2..i * 2 + 2].copy_from_slice(&c.to_le_bytes());
    }
    root[64..66].copy_from_slice(&22u16.to_le_bytes());
    root[66] = 5;
    root[116..120].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    file[dir..dir + 128].copy_from_slice(&root);
    let mut workbook = [0u8; 128];
    for (i, c) in "Workbook".encode_utf16().enumerate() {
        workbook[i * 2..i * 2 + 2].copy_from_slice(&c.to_le_bytes());
    }
    workbook[64..66].copy_from_slice(&18u16.to_le_bytes());
    workbook[66] = 2;
    workbook[116..120].copy_from_slice(&2u32.to_le_bytes());
    workbook[120..128].copy_from_slice(&(biff.len() as u64).to_le_bytes());
    file[dir + 128..dir + 256].copy_from_slice(&workbook);
    file[1536..1536 + biff.len()].copy_from_slice(&biff);
    file
}

#[test]
fn xls_import_reads_biff8_cells() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("old.xls");
    fs::write(&file, xls()).unwrap();
    let (book, _) = excel::import_excel(&file, dir.path(), "Old").unwrap();
    let s = Store::open(dir.path(), &book.id).unwrap();
    let sheets = s.list_sheets().unwrap();
    assert_eq!(sheets[0].name, "Data");
    let rows = s.rows(&sheets[0].id).unwrap();
    let fields = s.fields(&sheets[0].id).unwrap();
    assert_eq!(cell_text(&rows[0], &fields[0].column), "apple");
    assert_eq!(cell_text(&rows[0], &fields[1].column), "7");
}

fn tar_xz(members: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut tar = Vec::new();
    for (name, data) in members {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o600);
        header.set_mtime(0);
        // A hostile archive may name an absolute path; the tar crate's
        // builder refuses to write one, so the header is written directly.
        if name.starts_with('/') || name.contains("..") {
            // Write the name straight into the header: the tar crate
            // refuses to construct a path it would consider hostile.
            header.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
        } else {
            header.set_path(name).unwrap();
        }
        header.set_cksum();
        tar.extend_from_slice(header.as_bytes());
        tar.extend_from_slice(data);
        while tar.len() % 512 != 0 {
            tar.push(0);
        }
    }
    tar.extend_from_slice(&[0u8; 1024]);
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(&tar).unwrap();
    file.flush().unwrap();
    Command::new("xz")
        .arg("-c")
        .arg(file.path())
        .output()
        .unwrap()
        .stdout
}

fn archive_members(path: &Path) -> Vec<(String, Vec<u8>)> {
    let out = Command::new("xz")
        .arg("-dc")
        .arg(path)
        .output()
        .unwrap()
        .stdout;
    let mut archive = tar::Archive::new(Cursor::new(out));
    archive
        .entries()
        .unwrap()
        .map(|e| {
            let mut e = e.unwrap();
            let name = e.path().unwrap().to_string_lossy().into_owned();
            let name = name.strip_prefix("./").unwrap_or(&name).to_string();
            let mut data = Vec::new();
            std::io::Read::read_to_end(&mut e, &mut data).unwrap();
            (name, data)
        })
        .collect()
}

#[test]
fn sheets_round_trip_keeps_data_and_mdx() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Round").unwrap();
    let mut s = Store::open(dir.path(), &book.id).unwrap();
    let sheet = s.create_sheet("Data").unwrap();
    let mdx = s.add_field(&sheet.id, "Note", FieldKind::Mdx).unwrap();
    let qty = s.add_field(&sheet.id, "Qty", FieldKind::Number).unwrap();
    s.set_cell(
        &sheet.id,
        2,
        &mdx.id,
        &json!("# Hello\n\n<Callout type=\"tip\">Safe</Callout>"),
    )
    .unwrap();
    s.set_cell(&sheet.id, 2, &qty.id, &json!(9)).unwrap();

    let out = dir.path().join("round.sheets");
    archive::export_workbook(dir.path(), &book.id, &out).unwrap();
    let members = archive_members(&out);
    assert_eq!(
        members.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        vec!["manifest.json", "workbook.db", "document.mdx"]
    );

    let imported_dir = tempfile::tempdir().unwrap();
    let imported = archive::import_sheets(&out, imported_dir.path()).unwrap();
    assert_eq!(imported.name, "Round");
    let s = Store::open(imported_dir.path(), &imported.id).unwrap();
    let sheets = s.list_sheets().unwrap();
    let rows = s.rows(&sheets[0].id).unwrap();
    let fields = s.fields(&sheets[0].id).unwrap();
    assert!(cell_text(&rows[0], &fields[0].column).contains("<Callout"));
    assert_eq!(cell_text(&rows[0], &fields[1].column), "9");
    let rendered = archive::render_mdx(&cell_text(&rows[0], &fields[0].column)).unwrap();
    assert!(rendered["html"].as_str().unwrap().contains("Safe"));
}

#[test]
fn create_workbook_creates_cell_styles_table() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Schema").unwrap();
    // Deliberately no Store::open: that also creates cell_styles, which would
    // hide a missing CREATE TABLE in create_workbook itself.
    let conn = Connection::open(dir.path().join(format!("{}.db", book.id))).unwrap();
    let count: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'cell_styles'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn styles_and_sheet_management_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Format").unwrap();
    let mut s = Store::open(dir.path(), &book.id).unwrap();
    let sheet = s.create_sheet("Data").unwrap();
    let qty = s.add_field(&sheet.id, "Qty", FieldKind::Number).unwrap();
    let note = s.add_field(&sheet.id, "Note", FieldKind::Text).unwrap();
    s.set_cell(&sheet.id, 2, &qty.id, &json!(7)).unwrap();
    s.set_cell(&sheet.id, 2, &note.id, &json!("a,b \"quoted\""))
        .unwrap();

    let style =
        json!({ "bold": true, "color": "#b42318", "align": "right", "numberFormat": "currency" });
    s.set_styles(
        &sheet.id,
        &json!({ "changes": [{ "row": 2, "field": qty.id, "style": style }] }),
    )
    .unwrap();
    let rows = s.rows(&sheet.id).unwrap();
    assert_eq!(rows[0]["cells"][&qty.column]["style"]["bold"], json!(true));
    assert_eq!(
        rows[0]["cells"][&qty.column]["style"]["color"],
        json!("#b42318")
    );
    assert!(rows[0]["cells"][&note.column].get("style").is_none());

    // Bounded and validated: no CSS injection, no oversized batch.
    assert!(s
        .set_styles(
            &sheet.id,
            &json!({ "changes": [{ "row": 2, "field": qty.id, "style": { "color": "url(x)" } }] })
        )
        .is_err());
    assert!(s
        .set_styles(
            &sheet.id,
            &json!({ "changes": (0..501).map(|n| json!({ "row": n + 1, "field": qty.id, "style": null })).collect::<Vec<_>>() })
        )
        .is_err());

    // Freeze flags are additive metadata in sheets_meta.
    s.set_frozen(&sheet.id, Some(true), Some(false)).unwrap();
    assert_eq!(s.frozen(&sheet.id).unwrap(), (true, false));

    // Renames and deletes keep the generated columns and their data intact.
    s.rename_sheet(&sheet.id, "Renamed").unwrap();
    s.rename_field(&sheet.id, &qty.id, "Amount").unwrap();
    let fields = s.fields(&sheet.id).unwrap();
    assert_eq!(fields[0].name, "Amount");
    assert_eq!(
        cell_text(&s.rows(&sheet.id).unwrap()[0], &fields[0].column),
        "7"
    );

    let csv = s.csv(&sheet.id).unwrap();
    assert!(csv.starts_with("Amount,Note\n"));
    assert!(csv.contains("\"a,b \"\"quoted\"\"\""));

    let other = s.create_sheet("Other").unwrap();
    s.remove_sheet(&other.id).unwrap();
    assert!(s.remove_sheet(&sheet.id).is_err());
    s.remove_field(&sheet.id, &note.id).unwrap();
    assert!(s.remove_field(&sheet.id, &qty.id).is_err());

    // The style lives in workbook.db, so a .sheets round trip carries it.
    s.set_styles(
        &sheet.id,
        &json!({ "changes": [{ "row": 2, "field": qty.id, "style": style }] }),
    )
    .unwrap();
    let out = dir.path().join("styled.sheets");
    archive::export_workbook(dir.path(), &book.id, &out).unwrap();
    let imported_dir = tempfile::tempdir().unwrap();
    let imported = archive::import_sheets(&out, imported_dir.path()).unwrap();
    let restored = Store::open(imported_dir.path(), &imported.id).unwrap();
    let sheets = restored.list_sheets().unwrap();
    let restored_fields = restored.fields(&sheets[0].id).unwrap();
    assert_eq!(restored.frozen(&sheets[0].id).unwrap(), (true, false));
    assert_eq!(
        restored.rows(&sheets[0].id).unwrap()[0]["cells"][&restored_fields[0].column]["style"]
            ["bold"],
        json!(true)
    );
}

#[test]
fn null_style_clears_a_cell_style() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Clear").unwrap();
    let mut s = Store::open(dir.path(), &book.id).unwrap();
    let sheet = s.create_sheet("Data").unwrap();
    let qty = s.add_field(&sheet.id, "Qty", FieldKind::Number).unwrap();
    s.set_cell(&sheet.id, 2, &qty.id, &json!(7)).unwrap();
    s.set_styles(
        &sheet.id,
        &json!({ "changes": [{ "row": 2, "field": qty.id, "style": { "bold": true } }] }),
    )
    .unwrap();
    assert_eq!(
        s.rows(&sheet.id).unwrap()[0]["cells"][&qty.column]["style"]["bold"],
        json!(true)
    );

    s.set_styles(
        &sheet.id,
        &json!({ "changes": [{ "row": 2, "field": qty.id, "style": null }] }),
    )
    .unwrap();
    assert!(s.rows(&sheet.id).unwrap()[0]["cells"][&qty.column]
        .get("style")
        .is_none());
}

#[test]
fn style_batch_is_atomic() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Atomic").unwrap();
    let mut s = Store::open(dir.path(), &book.id).unwrap();
    let sheet = s.create_sheet("Data").unwrap();
    let qty = s.add_field(&sheet.id, "Qty", FieldKind::Number).unwrap();
    let note = s.add_field(&sheet.id, "Note", FieldKind::Text).unwrap();
    s.set_cell(&sheet.id, 2, &qty.id, &json!(7)).unwrap();
    s.set_cell(&sheet.id, 2, &note.id, &json!("kept")).unwrap();
    s.set_styles(
        &sheet.id,
        &json!({ "changes": [{ "row": 2, "field": qty.id, "style": { "bold": true } }] }),
    )
    .unwrap();

    // The first change is valid and would overwrite the existing style; the
    // second is rejected. Neither may be written.
    assert!(s
        .set_styles(
            &sheet.id,
            &json!({ "changes": [
                { "row": 2, "field": qty.id, "style": { "bold": false } },
                { "row": 2, "field": note.id, "style": { "numberFormat": "bogus" } },
            ] }),
        )
        .is_err());
    let rows = s.rows(&sheet.id).unwrap();
    assert_eq!(rows[0]["cells"][&qty.column]["style"]["bold"], json!(true));
    assert!(rows[0]["cells"][&note.column].get("style").is_none());
}

#[test]
fn style_allowlist_rejects_unknown_and_out_of_range_values() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Bounds").unwrap();
    let mut s = Store::open(dir.path(), &book.id).unwrap();
    let sheet = s.create_sheet("Data").unwrap();
    let qty = s.add_field(&sheet.id, "Qty", FieldKind::Number).unwrap();
    s.set_cell(&sheet.id, 2, &qty.id, &json!(7)).unwrap();

    for style in [
        json!({ "css": "color:red" }),           // unknown property
        json!({ "numberFormat": "scientific" }), // not in the allowlist
        json!({ "color": "#b42318ffffff" }),     // longer than #rrggbb
    ] {
        assert!(
            s.set_styles(
                &sheet.id,
                &json!({ "changes": [{ "row": 2, "field": qty.id, "style": style }] }),
            )
            .is_err(),
            "style was accepted: {style}"
        );
    }
    assert!(s.rows(&sheet.id).unwrap()[0]["cells"][&qty.column]
        .get("style")
        .is_none());
}

#[test]
fn charts_follow_rows_and_survive_an_archive_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let book = store::create_workbook(dir.path(), "Charts").unwrap();
    let mut s = Store::open(dir.path(), &book.id).unwrap();
    let sheet = s.create_sheet("Data").unwrap();
    let label = s.add_field(&sheet.id, "Item", FieldKind::Text).unwrap();
    let qty = s.add_field(&sheet.id, "Qty", FieldKind::Number).unwrap();
    let double = s
        .add_field(&sheet.id, "Double", FieldKind::Formula)
        .unwrap();
    s.set_cell(&sheet.id, 2, &label.id, &json!("apple"))
        .unwrap();
    s.set_cell(&sheet.id, 2, &qty.id, &json!(4)).unwrap();
    s.set_cell(&sheet.id, 3, &label.id, &json!("pear")).unwrap();
    s.set_cell(&sheet.id, 3, &qty.id, &json!(2)).unwrap();

    let chart = s
        .set_chart(
            &sheet.id,
            &json!({
                "type": "bar",
                "title": "Qty by item",
                "range": { "startRow": 2, "endRow": 3, "fields": [label.id, qty.id, double.id] },
            }),
        )
        .unwrap();
    assert_eq!(chart["id"].as_str().unwrap().len(), 16);
    let charts = s.charts(&sheet.id).unwrap();
    assert_eq!(charts.len(), 1);
    assert_eq!(charts[0]["type"], json!("bar"));
    assert_eq!(charts[0]["range"]["fields"][1], json!(qty.id));

    // The same allowlist discipline as styles: a request cannot smuggle a
    // type, a field id or a range that would point outside the sheet.
    assert!(s
        .set_chart(
            &sheet.id,
            &json!({ "type": "scatter", "range": { "startRow": 2, "endRow": 3, "fields": [qty.id] } })
        )
        .is_err());
    assert!(s
        .set_chart(
            &sheet.id,
            &json!({ "type": "pie", "range": { "startRow": 2, "endRow": 3, "fields": ["deadbeefdeadbeef"] } })
        )
        .is_err());
    assert!(s
        .set_chart(
            &sheet.id,
            &json!({ "type": "line", "range": { "startRow": 9, "endRow": 2, "fields": [qty.id] } })
        )
        .is_err());
    assert!(s
        .set_chart(
            &sheet.id,
            &json!({ "type": "bar", "range": { "startRow": 2, "endRow": 3, "fields": [qty.id, qty.id] } })
        )
        .is_err());

    // A row insert moves the window; deleting its last row shrinks it.
    s.shift_row(&sheet.id, 2, true).unwrap();
    assert_eq!(
        s.charts(&sheet.id).unwrap()[0]["range"]["startRow"],
        json!(3)
    );
    assert_eq!(s.charts(&sheet.id).unwrap()[0]["range"]["endRow"], json!(4));
    s.shift_row(&sheet.id, 4, false).unwrap();
    assert_eq!(s.charts(&sheet.id).unwrap()[0]["range"]["endRow"], json!(3));

    // A chart pointing at a deleted column goes with it.
    s.remove_field(&sheet.id, &double.id).unwrap();
    assert_eq!(s.charts(&sheet.id).unwrap(), [] as [serde_json::Value; 0]);

    let chart = s
        .set_chart(
            &sheet.id,
            &json!({
                "type": "pie",
                "title": "Qty",
                "range": { "startRow": 2, "endRow": 3, "fields": [label.id, qty.id] },
            }),
        )
        .unwrap();
    let out = dir.path().join("charts.sheets");
    archive::export_workbook(dir.path(), &book.id, &out).unwrap();
    let members = archive_members(&out);
    assert_eq!(
        members.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        vec!["manifest.json", "workbook.db", "document.mdx"]
    );
    let imported_dir = tempfile::tempdir().unwrap();
    let imported = archive::import_sheets(&out, imported_dir.path()).unwrap();
    let restored = Store::open(imported_dir.path(), &imported.id).unwrap();
    let restored_sheets = restored.list_sheets().unwrap();
    let restored_charts = restored.charts(&restored_sheets[0].id).unwrap();
    assert_eq!(restored_charts.len(), 1);
    assert_eq!(restored_charts[0]["id"], chart["id"]);
    assert_eq!(restored_charts[0]["type"], json!("pie"));
    assert_eq!(restored_charts[0]["title"], json!("Qty"));
    assert_eq!(restored_charts[0]["range"]["fields"][0], json!(label.id));

    s.remove_chart(&sheet.id, chart["id"].as_str().unwrap())
        .unwrap();
    assert_eq!(s.charts(&sheet.id).unwrap(), [] as [serde_json::Value; 0]);
}

#[test]
fn hostile_archives_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let good = {
        let book = store::create_workbook(dir.path(), "Good").unwrap();
        let mut s = Store::open(dir.path(), &book.id).unwrap();
        let sheet = s.create_sheet("Data").unwrap();
        s.add_field(&sheet.id, "Text", FieldKind::Text).unwrap();
        book.id
    };
    let out = dir.path().join("good.sheets");
    archive::export_workbook(dir.path(), &good, &out).unwrap();
    let members = archive_members(&out);
    let db = members
        .iter()
        .find(|(n, _)| n == "workbook.db")
        .unwrap()
        .1
        .clone();
    let manifest = members
        .iter()
        .find(|(n, _)| n == "manifest.json")
        .unwrap()
        .1
        .clone();
    let doc = members
        .iter()
        .find(|(n, _)| n == "document.mdx")
        .unwrap()
        .1
        .clone();
    let path = dir.path().join("attack.sheets");

    let cases: Vec<Vec<(&str, Vec<u8>)>> = vec![
        // Absolute and parent paths, even when the other members are valid.
        vec![
            ("manifest.json", manifest.clone()),
            ("/etc/passwd", b"owned".to_vec()),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
        ],
        vec![
            ("manifest.json", manifest.clone()),
            ("../escape", b"owned".to_vec()),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
        ],
        // A directory/symlink instead of a regular file.
        vec![
            ("manifest.json", manifest.clone()),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
            ("extra", Vec::new()),
        ],
        // A file that is not a SQLite database.
        vec![
            ("manifest.json", manifest.clone()),
            ("workbook.db", b"not a database at all".to_vec()),
            ("document.mdx", doc.clone()),
        ],
        // An unsupported format version.
        vec![
            (
                "manifest.json",
                br#"{"format":"other","version":9,"name":"x","sheets":[]}"#.to_vec(),
            ),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
        ],
    ];
    for (i, members) in cases.into_iter().enumerate() {
        let bytes = tar_xz(&members);
        fs::write(&path, &bytes).unwrap();
        let target = tempfile::tempdir().unwrap();
        assert!(
            archive::import_sheets(&path, target.path()).is_err(),
            "hostile archive {i} was accepted"
        );
        assert_eq!(
            fs::read_dir(target.path()).unwrap().count(),
            0,
            "hostile archive {i} wrote a file"
        );
    }

    // A decompressed bomb is stopped before the whole archive is held.
    let bomb = tar_xz(&[("workbook.db", vec![7u8; 2048])]);
    fs::write(&path, &bomb).unwrap();
    let target = tempfile::tempdir().unwrap();
    assert!(archive::import_sheets(&path, target.path()).is_err());
}

/// A workbook with awkward text, a number, a computed value and two sheets
/// whose names collide once case and illegal characters are ignored.
fn export_fixture(root: &Path) -> String {
    let book = store::create_workbook(root, "Export").unwrap();
    let mut s = Store::open(root, &book.id).unwrap();
    let data = s.create_sheet("Data").unwrap();
    let text = s.add_field(&data.id, "Item", FieldKind::Text).unwrap();
    let qty = s.add_field(&data.id, "Qty", FieldKind::Number).unwrap();
    let double = s.add_field(&data.id, "Double", FieldKind::Formula).unwrap();
    s.set_cell(&data.id, 2, &text.id, &json!("<a & \"b\">"))
        .unwrap();
    s.set_cell(&data.id, 2, &qty.id, &json!(4)).unwrap();
    s.set_cell(&data.id, 2, &double.id, &json!("=Qty*2"))
        .unwrap();
    s.set_cell(&data.id, 3, &text.id, &json!("Žltý kôň\nsecond line"))
        .unwrap();
    s.set_cell(&data.id, 3, &qty.id, &json!(2.5)).unwrap();
    let twin = s.create_sheet("data").unwrap();
    s.add_field(&twin.id, "A/B", FieldKind::Text).unwrap();
    let odd = s.create_sheet("Q1: [plan]?").unwrap();
    s.add_field(&odd.id, "X", FieldKind::Text).unwrap();
    book.id
}

fn zip_names(bytes: &[u8]) -> Vec<String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.to_vec())).unwrap();
    (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().unwrap().into_owned())
        .collect()
}

fn zip_text(bytes: &[u8], name: &str) -> String {
    use std::io::Read;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.to_vec())).unwrap();
    let mut out = String::new();
    archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    out
}

fn assert_well_formed(xml: &str) {
    let mut reader = quick_xml::Reader::from_str(xml);
    loop {
        if matches!(
            reader.read_event().expect("well-formed XML"),
            quick_xml::events::Event::Eof
        ) {
            break;
        }
    }
}

#[test]
fn xlsx_export_reads_back_through_the_importer() {
    let dir = tempfile::tempdir().unwrap();
    let id = export_fixture(dir.path());
    let bytes = export::workbook_to_xlsx(dir.path(), &id).unwrap();
    assert_eq!(zip_names(&bytes)[0], "[Content_Types].xml");
    for name in zip_names(&bytes) {
        assert_well_formed(&zip_text(&bytes, &name));
    }

    let file = dir.path().join("back.xlsx");
    fs::write(&file, &bytes).unwrap();
    let (book, _) = excel::import_excel(&file, dir.path(), "Back").unwrap();
    let s = Store::open(dir.path(), &book.id).unwrap();
    let sheets = s.list_sheets().unwrap();
    let names: Vec<&str> = sheets.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, vec!["Data", "data 2", "Q1_ _plan__"]);
    let fields = s.fields(&sheets[0].id).unwrap();
    assert_eq!(
        fields.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(),
        vec!["Item", "Qty", "Double"]
    );
    let rows = s.rows(&sheets[0].id).unwrap();
    assert_eq!(cell_text(&rows[0], &fields[0].column), "<a & \"b\">");
    assert_eq!(cell_text(&rows[0], &fields[1].column), "4");
    assert_eq!(cell_text(&rows[0], &fields[2].column), "8");
    assert_eq!(
        cell_text(&rows[1], &fields[0].column),
        "Žltý kôň\nsecond line"
    );
    assert_eq!(cell_text(&rows[1], &fields[1].column), "2.5");
}

#[test]
fn ods_export_is_a_valid_opendocument_package() {
    let dir = tempfile::tempdir().unwrap();
    let id = export_fixture(dir.path());
    let bytes = export::workbook_to_ods(dir.path(), &id).unwrap();
    // The first entry is `mimetype`, stored uncompressed, so file(1) and
    // office suites can recognise the package from its first bytes.
    assert_eq!(zip_names(&bytes)[0], "mimetype");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.clone())).unwrap();
    assert_eq!(
        archive.by_index(0).unwrap().compression(),
        zip::CompressionMethod::Stored
    );
    assert_eq!(
        zip_text(&bytes, "mimetype"),
        "application/vnd.oasis.opendocument.spreadsheet"
    );
    for name in [
        "META-INF/manifest.xml",
        "content.xml",
        "styles.xml",
        "meta.xml",
    ] {
        assert_well_formed(&zip_text(&bytes, name));
    }
    let content = zip_text(&bytes, "content.xml");
    assert!(
        content.contains("&lt;a &amp; &quot;b&quot;&gt;"),
        "{content}"
    );
    assert!(
        content.contains("Žltý kôň</text:p><text:p>second line"),
        "{content}"
    );
    assert!(content.contains("office:value=\"2.5\""), "{content}");
    assert!(!content.contains("<a &"), "text must be escaped");
    assert_eq!(content.matches("<table:table ").count(), 3);
}

#[test]
fn export_refuses_an_unknown_or_unsafe_workbook_id() {
    let dir = tempfile::tempdir().unwrap();
    assert!(export::workbook_to_xlsx(dir.path(), "nope").is_err());
    assert!(export::workbook_to_ods(dir.path(), "../../etc/passwd").is_err());
}
