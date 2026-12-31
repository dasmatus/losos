use super::*;

#[test]
fn unpack_refuses_parent_component() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let bytes = base(Kind::Paper, &[("../evil", b"x", tar::EntryType::Regular)]);
    assert!(matches!(unpack(&bytes), Err(ArchiveError::Unsafe(_))));
}

#[test]
fn unpack_refuses_absolute_path() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let bytes = base(Kind::Paper, &[("/etc/x", b"x", tar::EntryType::Regular)]);
    assert!(matches!(unpack(&bytes), Err(ArchiveError::Unsafe(_))));
}

#[test]
fn unpack_refuses_symlink_member() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    // A symlink member `media/a.png`, built by hand.
    let bytes = base(
        Kind::Paper,
        &[("media/a.png", &[], tar::EntryType::Symlink)],
    );
    assert!(matches!(unpack(&bytes), Err(ArchiveError::NotRegular(_))));
}

#[test]
fn unpack_refuses_unexpected_member() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let bytes = base(
        Kind::Paper,
        &[("script.sh", b"echo hi", tar::EntryType::Regular)],
    );
    assert!(matches!(unpack(&bytes), Err(ArchiveError::Unexpected(_))));
}

#[test]
fn unpack_refuses_media_member_missing_from_manifest() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let bytes = base(
        Kind::Paper,
        &[("media/x.png", b"PNG", tar::EntryType::Regular)],
    );
    assert!(matches!(unpack(&bytes), Err(ArchiveError::Unexpected(_))));
}

#[test]
fn unpack_refuses_mimetype_not_matching_kind() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let manifest = serde_json::json!({
        "format": "losos-office",
        "version": 1,
        "kind": "paper",
        "name": "Doc",
        "media": [],
    })
    .to_string();
    let bytes = packed(&[
        (
            "mimetype",
            Kind::Slides.mimetype().as_bytes(),
            tar::EntryType::Regular,
        ),
        (
            "manifest.json",
            manifest.as_bytes(),
            tar::EntryType::Regular,
        ),
        ("document.mdx", b"hello", tar::EntryType::Regular),
    ]);
    assert!(matches!(unpack(&bytes), Err(ArchiveError::KindMismatch)));
}

#[test]
fn unpack_refuses_document_over_max_document() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let big = vec![b'x'; PackageLimits::document(Kind::Paper) + 1];
    let manifest = serde_json::json!({
        "format": "losos-office",
        "version": 1,
        "kind": "paper",
        "name": "Doc",
        "media": [],
    })
    .to_string();
    let bytes = packed(&[
        (
            "mimetype",
            Kind::Paper.mimetype().as_bytes(),
            tar::EntryType::Regular,
        ),
        (
            "manifest.json",
            manifest.as_bytes(),
            tar::EntryType::Regular,
        ),
        ("document.mdx", big.as_slice(), tar::EntryType::Regular),
    ]);
    assert!(matches!(unpack(&bytes), Err(ArchiveError::TooLarge)));
}
