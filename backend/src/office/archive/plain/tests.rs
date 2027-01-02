use super::*;
use crate::office::archive::{pack, pack_plain};

fn canvas() -> &'static str {
    r#"{"nodes":[{"type":"text","text":"Buy milk"}],"edges":[]}"#
}

fn no_xz() -> bool {
    Command::new("xz").arg("--version").output().is_err()
}

#[test]
fn the_document_is_read_without_the_pictures() {
    if no_xz() {
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Plan.CANVASX");
    let mut package = crate::office::archive::unpack(
        &pack_plain(Kind::Canvas, "Plan", canvas(), &mut |_| None).unwrap(),
    )
    .unwrap();
    // More than a pipe holds, so the program is stopped while it writes.
    package
        .media_mut()
        .push(("big.bmp".into(), vec![7; 1 << 20]));
    let packed = pack(&package).unwrap();
    std::fs::write(&path, &packed).unwrap();
    assert_eq!(Plain::peek(&path, 1 << 20).unwrap(), canvas().as_bytes());
    assert_eq!(Plain::file(&path, 7).unwrap(), &canvas().as_bytes()[..7]);
    assert_eq!(
        Plain::read("Plan.canvasx", packed).unwrap(),
        canvas().as_bytes()
    );
}

#[test]
fn a_file_that_is_not_packed_is_read_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Plan.canvas");
    std::fs::write(&path, canvas()).unwrap();
    assert_eq!(Plain::file(&path, 1 << 20).unwrap(), canvas().as_bytes());
    assert_eq!(
        Plain::read("Plan.canvas", b"{}".to_vec()).unwrap(),
        b"{}".to_vec()
    );
    let broken = folder.path().join("Broken.canvasx");
    std::fs::write(&broken, canvas()).unwrap();
    assert!(Plain::peek(&broken, 1 << 20).is_none());
}
