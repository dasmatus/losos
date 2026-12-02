//! Export a whole workbook as .xlsx (OOXML) or .ods (OpenDocument), by hand.

use std::io::Write;
use std::path::Path;

use super::store::{FieldKind, Store};

pub(crate) enum Val {
    Empty,
    Text(String),
    Num(f64),
    Bool(bool),
}
pub(crate) struct Table {
    pub name: String,
    pub rows: Vec<Vec<Val>>,
} // rows[0] is the header row (field names)

const MAX_TOTAL_CELLS: usize = 2_000_000;
const MAX_SHEET_NAME: usize = 31;
const TOO_LARGE: &str = "workbook is too large to export";
const ODS_MIMETYPE: &str = "application/vnd.oasis.opendocument.spreadsheet";
const XML_DECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

pub(crate) fn tables(root: &Path, id: &str) -> Result<Vec<Table>, String> {
    let store = Store::open(root, id)?;
    let sheets = store.list_sheets()?;
    let mut out: Vec<Table> = Vec::with_capacity(sheets.len());
    let mut used_names: Vec<String> = Vec::with_capacity(sheets.len());
    let mut total_cells: usize = 0;
    for sheet in &sheets {
        let fields = store.fields(&sheet.id)?;
        let rows = store.rows(&sheet.id)?;
        let name = sanitize_sheet_name(&sheet.name, &used_names);
        used_names.push(name.clone());
        let width = fields.len();
        let mut table_rows: Vec<Vec<Val>> = Vec::with_capacity(rows.len() + 1);
        let mut header: Vec<Val> = Vec::with_capacity(width);
        for field in &fields {
            header.push(Val::Text(field.name.clone()));
        }
        table_rows.push(header);
        for row in &rows {
            let mut vals: Vec<Val> = Vec::with_capacity(width);
            for field in &fields {
                let cell = row
                    .get("cells")
                    .and_then(|c| c.get(&field.column))
                    .and_then(|c| c.get("value").or_else(|| c.get("raw")));
                vals.push(cell_value(cell, &field.kind));
            }
            table_rows.push(vals);
        }
        total_cells += table_rows.iter().map(|r| r.len()).sum::<usize>();
        out.push(Table {
            name,
            rows: table_rows,
        });
    }
    if total_cells > MAX_TOTAL_CELLS {
        return Err(TOO_LARGE.to_string());
    }
    Ok(out)
}

pub fn workbook_to_xlsx(root: &Path, id: &str) -> Result<Vec<u8>, String> {
    let tables = tables(root, id)?;
    let parts = build_xlsx_parts(&tables);
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::<u8>::new()));
    for (name, contents) in &parts {
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer
            .start_file(name, options)
            .map_err(|e| e.to_string())?;
        writer
            .write_all(contents.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let cursor = writer.finish().map_err(|e| e.to_string())?;
    Ok(cursor.into_inner())
}

pub fn workbook_to_ods(root: &Path, id: &str) -> Result<Vec<u8>, String> {
    let tables = tables(root, id)?;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::<u8>::new()));
    zip_add(
        &mut writer,
        "mimetype",
        ODS_MIMETYPE.as_bytes(),
        zip::CompressionMethod::Stored,
    )?;
    zip_add(
        &mut writer,
        "META-INF/manifest.xml",
        ods_manifest_xml().as_bytes(),
        zip::CompressionMethod::Deflated,
    )?;
    zip_add(
        &mut writer,
        "content.xml",
        ods_content_xml(&tables).as_bytes(),
        zip::CompressionMethod::Deflated,
    )?;
    zip_add(
        &mut writer,
        "styles.xml",
        ods_styles_xml().as_bytes(),
        zip::CompressionMethod::Deflated,
    )?;
    zip_add(
        &mut writer,
        "meta.xml",
        ods_meta_xml().as_bytes(),
        zip::CompressionMethod::Deflated,
    )?;
    let cursor = writer.finish().map_err(|e| e.to_string())?;
    Ok(cursor.into_inner())
}

pub(crate) fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            c => out.push(c),
        }
    }
    out
}

pub(crate) fn col_letter(index: usize) -> String {
    let mut n = index + 1;
    let mut buf: Vec<char> = Vec::new();
    while n > 0 {
        n -= 1;
        buf.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    buf.iter().rev().collect()
}

fn cell_value(cell: Option<&serde_json::Value>, kind: &FieldKind) -> Val {
    let value = match cell {
        Some(v) => v,
        None => return Val::Empty,
    };
    let val = match value {
        serde_json::Value::Null => Val::Empty,
        serde_json::Value::String(s) => {
            if matches!(kind, FieldKind::Number) {
                if let Ok(n) = s.parse::<f64>() {
                    Val::Num(n)
                } else {
                    Val::Text(s.clone())
                }
            } else {
                Val::Text(s.clone())
            }
        }
        serde_json::Value::Number(n) => match n.as_f64() {
            Some(f) => Val::Num(f),
            None => Val::Empty,
        },
        serde_json::Value::Bool(b) => Val::Bool(*b),
        _ => Val::Empty,
    };
    match val {
        Val::Num(n) if !n.is_finite() => Val::Empty,
        other => other,
    }
}

fn is_invalid_sheet_char(c: char) -> bool {
    matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\')
}

fn sanitize_sheet_name(raw: &str, used: &[String]) -> String {
    let replaced: String = raw
        .chars()
        .map(|c| if is_invalid_sheet_char(c) { '_' } else { c })
        .collect();
    let trimmed = replaced.trim();
    let truncated: String = trimmed.chars().take(MAX_SHEET_NAME).collect();
    let base = if truncated.is_empty() {
        "Sheet".to_string()
    } else {
        truncated
    };
    if !name_is_used(used, &base) {
        return base;
    }
    let mut n: u32 = 2;
    loop {
        let suffix = format!(" {}", n);
        let keep = MAX_SHEET_NAME.saturating_sub(suffix.chars().count());
        let stem: String = base.chars().take(keep).collect();
        let candidate = format!("{}{}", stem, suffix);
        if !name_is_used(used, &candidate) {
            return candidate;
        }
        n += 1;
    }
}

fn name_is_used(used: &[String], name: &str) -> bool {
    let lower = name.to_lowercase();
    used.iter().any(|u| u.to_lowercase() == lower)
}

fn fmt_num(n: f64) -> String {
    format!("{}", n)
}

fn zip_add(
    writer: &mut zip::ZipWriter<std::io::Cursor<Vec<u8>>>,
    name: &str,
    contents: &[u8],
    compression: zip::CompressionMethod,
) -> Result<(), String> {
    let options = zip::write::SimpleFileOptions::default().compression_method(compression);
    writer
        .start_file(name, options)
        .map_err(|e| e.to_string())?;
    writer.write_all(contents).map_err(|e| e.to_string())?;
    Ok(())
}

fn ods_manifest_xml() -> String {
    let mut s = String::new();
    s.push_str(XML_DECL);
    s.push_str("<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\">\n");
    s.push_str(&format!(
        "<manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{}\"/>\n",
        ODS_MIMETYPE
    ));
    s.push_str("<manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\n");
    s.push_str("<manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/>\n");
    s.push_str(
        "<manifest:file-entry manifest:full-path=\"meta.xml\" manifest:media-type=\"text/xml\"/>\n",
    );
    s.push_str("</manifest:manifest>");
    s
}

fn ods_content_xml(tables: &[Table]) -> String {
    let mut s = String::new();
    s.push_str(XML_DECL);
    s.push_str("<office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.3\">\n");
    s.push_str("<office:body>\n<office:spreadsheet>\n");
    for t in tables {
        s.push_str(&format!(
            "<table:table table:name=\"{}\">\n",
            xml_escape(&t.name)
        ));
        for row in &t.rows {
            s.push_str("<table:table-row>");
            for cell in row {
                s.push_str(&ods_cell(cell));
            }
            s.push_str("</table:table-row>\n");
        }
        s.push_str("</table:table>\n");
    }
    s.push_str("</office:spreadsheet>\n</office:body>\n</office:document-content>");
    s
}

fn ods_cell(cell: &Val) -> String {
    match cell {
        Val::Empty => "<table:table-cell/>".to_string(),
        Val::Text(t) => {
            let mut s = String::from("<table:table-cell office:value-type=\"string\">");
            for part in t.split('\n') {
                s.push_str("<text:p>");
                s.push_str(&xml_escape(part));
                s.push_str("</text:p>");
            }
            s.push_str("</table:table-cell>");
            s
        }
        Val::Num(n) => {
            let num = xml_escape(&fmt_num(*n));
            format!(
                "<table:table-cell office:value-type=\"float\" office:value=\"{}\"><text:p>{}</text:p></table:table-cell>",
                num, num
            )
        }
        Val::Bool(b) => {
            let (v, t) = if *b {
                ("true", "TRUE")
            } else {
                ("false", "FALSE")
            };
            format!(
                "<table:table-cell office:value-type=\"boolean\" office:boolean-value=\"{}\"><text:p>{}</text:p></table:table-cell>",
                v, t
            )
        }
    }
}

fn ods_styles_xml() -> String {
    format!(
        "{}<office:document-styles xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" office:version=\"1.3\"><office:styles/></office:document-styles>",
        XML_DECL
    )
}

fn ods_meta_xml() -> String {
    format!(
        "{}<office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" office:version=\"1.3\"><office:meta/></office:document-meta>",
        XML_DECL
    )
}

fn sheet_xml(table: &Table) -> String {
    let mut s = String::new();
    s.push_str(XML_DECL);
    s.push_str("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\n<sheetData>\n");
    for (ri, row) in table.rows.iter().enumerate() {
        let r = ri + 1;
        s.push_str(&format!("<row r=\"{}\">", r));
        for (ci, cell) in row.iter().enumerate() {
            let reference = format!("{}{}", col_letter(ci), r);
            match cell {
                Val::Empty => {}
                Val::Text(t) => {
                    s.push_str(&format!(
                        "<c r=\"{}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                        reference,
                        xml_escape(t)
                    ));
                }
                Val::Num(n) => {
                    s.push_str(&format!(
                        "<c r=\"{}\"><v>{}</v></c>",
                        reference,
                        fmt_num(*n)
                    ));
                }
                Val::Bool(b) => {
                    s.push_str(&format!(
                        "<c r=\"{}\" t=\"b\"><v>{}</v></c>",
                        reference,
                        if *b { 1 } else { 0 }
                    ));
                }
            }
        }
        s.push_str("</row>\n");
    }
    s.push_str("</sheetData>\n</worksheet>");
    s
}

fn build_xlsx_parts(tables: &[Table]) -> Vec<(String, String)> {
    let n = tables.len();
    let mut parts: Vec<(String, String)> = Vec::with_capacity(n + 5);

    let mut ct = String::new();
    ct.push_str(XML_DECL);
    ct.push_str("<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n");
    ct.push_str("<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n");
    ct.push_str("<Default Extension=\"xml\" ContentType=\"application/xml\"/>\n");
    ct.push_str("<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\n");
    ct.push_str("<Override PartName=\"/_rels/.rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n");
    ct.push_str("<Override PartName=\"/xl/_rels/workbook.xml.rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n");
    ct.push_str("<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\n");
    for i in 1..=n {
        ct.push_str(&format!(
            "<Override PartName=\"/xl/worksheets/sheet{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\n",
            i
        ));
    }
    ct.push_str("</Types>");
    parts.push(("[Content_Types].xml".to_string(), ct));

    let root_rels = format!(
        "{}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\n</Relationships>",
        XML_DECL
    );
    parts.push(("_rels/.rels".to_string(), root_rels));

    let mut wb = String::new();
    wb.push_str(XML_DECL);
    wb.push_str("<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\n<sheets>\n");
    for (i, t) in tables.iter().enumerate() {
        wb.push_str(&format!(
            "<sheet name=\"{}\" sheetId=\"{}\" r:id=\"rId{}\"/>\n",
            xml_escape(&t.name),
            i + 1,
            i + 1
        ));
    }
    wb.push_str("</sheets>\n</workbook>");
    parts.push(("xl/workbook.xml".to_string(), wb));

    let mut rels = String::new();
    rels.push_str(XML_DECL);
    rels.push_str(
        "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n",
    );
    for i in 1..=n {
        rels.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{}.xml\"/>\n",
            i, i
        ));
    }
    rels.push_str(&format!(
        "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\n",
        n + 1
    ));
    rels.push_str("</Relationships>");
    parts.push(("xl/_rels/workbook.xml.rels".to_string(), rels));

    let styles = format!(
        "{}<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\n<fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>\n<fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills>\n<borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\n<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\n<cellXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/></cellXfs>\n</styleSheet>",
        XML_DECL
    );
    parts.push(("xl/styles.xml".to_string(), styles));

    for (i, t) in tables.iter().enumerate() {
        parts.push((format!("xl/worksheets/sheet{}.xml", i + 1), sheet_xml(t)));
    }

    parts
}
