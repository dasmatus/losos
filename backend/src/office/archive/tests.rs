use super::*;
mod plain;
mod refusals;

/// Tars arbitrary `(name, bytes, entry type)` entries and xz-compresses
/// with `crate::sheets::archive::xz_compress`. Built by hand with
/// `tar::Header::new_gnu`, `set_entry_type` and `set_link_name`.
fn packed(entries: &[(&str, &[u8], tar::EntryType)]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    for (name, bytes, kind) in entries {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o600);
        header.set_mtime(0);
        header.set_uid(0);
        header.set_gid(0);
        header.set_entry_type(*kind);
        if *kind == tar::EntryType::Symlink {
            header.set_link_name("target").unwrap();
        }
        // Written straight into the header: `append_data` would refuse
        // the hostile names these tests need.
        let raw = name.as_bytes();
        header.as_gnu_mut().unwrap().name[..raw.len()].copy_from_slice(raw);
        header.set_cksum();
        builder.append(&header, *bytes).unwrap();
    }
    let tar = builder.into_inner().unwrap();
    crate::sheets::archive::Xz::xz_compress(&tar, usize::MAX, u64::MAX).unwrap()
}

/// A minimal valid packed document for `kind`, plus `extra` members.
fn base(kind: Kind, extra: &[(&str, &[u8], tar::EntryType)]) -> Vec<u8> {
    let manifest = serde_json::json!({
        "format": "losos-office",
        "version": 1,
        "kind": kind.as_str(),
        "name": "Doc",
        "media": [],
    })
    .to_string();
    let mut entries: Vec<(&str, &[u8], tar::EntryType)> = vec![
        (
            "mimetype",
            kind.mimetype().as_bytes(),
            tar::EntryType::Regular,
        ),
        (
            "manifest.json",
            manifest.as_bytes(),
            tar::EntryType::Regular,
        ),
        (
            MemberName::document(kind),
            b"hello",
            tar::EntryType::Regular,
        ),
    ];
    entries.extend_from_slice(extra);
    packed(&entries)
}

#[test]
fn round_trip_per_kind() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    for kind in [Kind::Paper, Kind::Slides, Kind::Template] {
        let mut media = vec![("image1.png".to_string(), vec![1, 2, 3, 4])];
        if kind == Kind::Slides {
            // Two pictures for a presentation.
            media.push(("image2.png".to_string(), vec![9, 8, 7]));
            media.sort_by(|a, b| a.0.cmp(&b.0));
        }
        let pkg = Package::build()
            .kind(kind)
            .name("Report".to_string())
            .document("# Title\n\nSome *MDX* text.\n".to_string())
            .media(media)
            .done();
        let bytes = pack(&pkg).unwrap();
        assert_eq!(unpack(&bytes).unwrap(), pkg);
    }
}

#[test]
fn replace_document_keeps_media_and_name() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let pkg = Package::build()
        .kind(Kind::Paper)
        .name("Keep".to_string())
        .document("old".to_string())
        .media(vec![("image1.png".to_string(), vec![5, 6, 7])])
        .done();
    let bytes = pack(&pkg).unwrap();
    let out = replace_document(&bytes, "new document").unwrap();
    let back = unpack(&out).unwrap();
    assert_eq!(*back.document(), "new document");
    assert_eq!(*back.name(), *pkg.name());
    assert_eq!(*back.media(), *pkg.media());
    assert_eq!(back.kind(), pkg.kind());
}
