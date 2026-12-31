use super::*;
use std::io::Write;

#[test]
fn office_documents_are_read_from_their_zip() {
    let dir = assert_fs::TempDir::new().unwrap();
    let path = dir.path().join("plan.odt");
    let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", opts).unwrap();
    zip.write_all(b"application/vnd.oasis.opendocument.text")
        .unwrap();
    zip.start_file("content.xml", opts).unwrap();
    zip.write_all(
        b"<office:text><text:p>Tax return</text:p><text:p>due in May</text:p></office:text>",
    )
    .unwrap();
    zip.finish().unwrap();
    let size = std::fs::metadata(&path).unwrap().len();
    let text = extract(&path, size, None).unwrap();
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>(),
        ["Tax", "return", "due", "in", "May"]
    );
}

#[test]
fn binary_files_are_not_text() {
    let dir = assert_fs::TempDir::new().unwrap();
    let blob = dir.path().join("blob.weird");
    std::fs::write(&blob, b"\x00\x01\x02text").unwrap();
    assert_eq!(extract(&blob, 7, None), None);
    let readme = dir.path().join("README");
    std::fs::write(&readme, "Read me first").unwrap();
    assert_eq!(extract(&readme, 13, None).as_deref(), Some("Read me first"));
    let pdf = dir.path().join("scan.pdf");
    std::fs::write(&pdf, b"%PDF-1.4").unwrap();
    assert_eq!(extract(&pdf, 8, None), None, "no pdftotext, no PDFs");
}

#[test]
fn a_packed_diagram_is_found_by_its_words() {
    use crate::office::archive::{pack_plain, Kind};
    if Command::new("xz").arg("--version").output().is_err() {
        return;
    }
    let dir = assert_fs::TempDir::new().unwrap();
    let path = dir.path().join("Plan.canvasx");
    let canvas = r#"{"nodes":[{"type":"text","text":"Repaint the shed"}]}"#;
    let packed = pack_plain(Kind::Canvas, "Plan", canvas, &mut |_| None).unwrap();
    std::fs::write(&path, &packed).unwrap();
    let text = extract(&path, packed.len() as u64, None).unwrap();
    assert!(text.contains("Repaint the shed"), "{text}");
}
